<script setup lang="ts">
import { computed, ref } from "vue";
import { formatBytes, formatBytesBinary } from "../lib/format";
import { useKuras, type NavView } from "../stores/kuras";

const { state, setView } = useKuras();
const hoveredKey = ref<string | null>(null);

interface Segment {
  key: string;
  label: string;
  bytes: number;
  color: string;
  view?: NavView;
}

const segments = computed<Segment[]>(() => {
  const overview = state.overview;
  const disk = overview?.disk;
  if (!disk || disk.total_bytes === 0) return [];

  if (!state.report) {
    const vols = overview?.volumes ?? [];
    if (vols.length > 0) {
      const sumRole = (roles: string[]) =>
        vols.filter((v) => roles.includes(v.role)).reduce((s, v) => s + v.used_bytes, 0);

      const dataBytes = sumRole(["Data"]);
      const sysBytes = sumRole(["System"]);
      const vmBytes = sumRole(["VM"]);
      const bootBytes = sumRole(["Preboot", "Recovery", "Update", "xART", "Hardware", "iSCPreboot"]);

      const list: Segment[] = [
        { key: "data", label: "Data & Aplikasi", bytes: dataBytes, color: "#3b82f6" },
        { key: "vm", label: "VM / Swap", bytes: vmBytes, color: "#d97706" },
        { key: "system", label: "macOS System", bytes: sysBytes, color: "#64748b" },
        { key: "boot", label: "Preboot & Recovery", bytes: bootBytes, color: "#8b5cf6" },
        { key: "free", label: "Kosong", bytes: disk.available_bytes, color: "var(--surface-active)" },
      ];
      return list.filter((s) => s.bytes > 0);
    }

    return [
      { key: "used", label: "Terpakai", bytes: disk.used_bytes, color: "#3b82f6" },
      { key: "free", label: "Kosong", bytes: disk.available_bytes, color: "var(--surface-active)" },
    ];
  }

  const sumGroup = (g: string) =>
    state.report!.categories.filter((c) => c.group === g).reduce((s, c) => s + c.total_bytes, 0);

  const sysBytes = sumGroup("system");
  const devBytes = sumGroup("dev");
  const filesBytes = sumGroup("files");
  const appsBytes = state.report.apps.reduce((s, a) => s + a.total_bytes, 0);

  const vols = overview?.volumes ?? [];
  const osAndVmBytes = vols
    .filter((v) => ["System", "VM", "Preboot", "Recovery", "Update"].includes(v.role))
    .reduce((s, v) => s + v.used_bytes, 0);

  const categorized = sysBytes + devBytes + filesBytes + appsBytes + osAndVmBytes;
  const otherData = Math.max(0, disk.used_bytes - categorized);

  const list: Segment[] = [
    { key: "system", label: "Cache & Sistem", bytes: sysBytes, color: "#0d9488", view: "smart_clean" },
    { key: "dev", label: "Dev & Docker", bytes: devBytes, color: "#3b82f6", view: "dev" },
    { key: "files", label: "Documents & Files", bytes: filesBytes, color: "#d97706", view: "files" },
    { key: "apps", label: "Aplikasi", bytes: appsBytes, color: "#8b5cf6", view: "apps" },
    { key: "os_vm", label: "macOS & VM", bytes: osAndVmBytes, color: "#64748b" },
    { key: "other", label: "Data Lainnya", bytes: otherData, color: "#71717a" },
    { key: "free", label: "Kosong", bytes: disk.available_bytes, color: "var(--surface-active)" },
  ];
  return list.filter((s) => s.bytes > 0);
});

const hoveredSegment = computed(() =>
  hoveredKey.value ? segments.value.find((s) => s.key === hoveredKey.value) ?? null : null
);

function pctValue(bytes: number): string {
  const total = state.overview?.disk.total_bytes ?? 0;
  if (total === 0) return "0%";
  const p = (bytes / total) * 100;
  return p < 1 && p > 0 ? "<1%" : `${p.toFixed(1)}%`;
}

function barWidth(bytes: number): number {
  const total = state.overview?.disk.total_bytes ?? 0;
  if (total === 0) return 0;
  return Math.max(0.8, (bytes / total) * 100);
}
</script>

<template>
  <div class="rounded-xl border border-[var(--border)] bg-[var(--surface-elevated)] p-5">
    <div class="flex items-baseline justify-between gap-4 mb-3.5 min-h-[38px]">
      <div>
        <h2 class="text-[14px] font-semibold tracking-tight text-[var(--text)]">
          Penyimpanan Utama
        </h2>
        <p class="text-[12px] text-[var(--text-muted)] mt-0.5">
          {{ state.report ? "Arahkan kursor untuk detail, klik segmen untuk membuka kategorinya" : "Arahkan kursor untuk detail volume — jalankan Scan Disk untuk rincian kategori" }}
        </p>
      </div>

      <!-- Instant hover detail readout -->
      <div v-if="hoveredSegment" class="text-right tabular-nums shrink-0">
        <div class="flex items-center justify-end gap-2">
          <span
            class="w-2 h-2 rounded-full shrink-0"
            :style="{ backgroundColor: hoveredSegment.color }"
          />
          <span class="text-[13px] font-semibold text-[var(--text)]">
            {{ hoveredSegment.label }}
          </span>
          <span class="text-[13px] font-semibold text-[var(--accent)]">
            {{ formatBytes(hoveredSegment.bytes) }}
          </span>
        </div>
        <div class="text-[11px] text-[var(--text-muted)] mt-0.5">
          {{ formatBytesBinary(hoveredSegment.bytes) }} · {{ pctValue(hoveredSegment.bytes) }}
          <span v-if="hoveredSegment.view"> · Klik untuk buka</span>
        </div>
      </div>

      <div v-else-if="state.overview" class="text-right tabular-nums shrink-0">
        <span class="text-[16px] font-semibold tracking-tight text-[var(--text)]">
          {{ formatBytes(state.overview.disk.used_bytes) }}
        </span>
        <span class="text-[12px] text-[var(--text-muted)] ml-1">
          dari {{ formatBytes(state.overview.disk.total_bytes) }}
        </span>
      </div>
    </div>

    <div
      class="h-4.5 w-full rounded-[7px] overflow-hidden flex gap-[2px] bg-[var(--bg)] p-[2px] border border-[var(--border)]"
      @mouseleave="hoveredKey = null"
    >
      <button
        v-for="seg in segments"
        :key="seg.key"
        type="button"
        :disabled="!seg.view"
        @mouseenter="hoveredKey = seg.key"
        @focus="hoveredKey = seg.key"
        @blur="hoveredKey = null"
        @click="seg.view && setView(seg.view)"
        class="h-full first:rounded-l-[5px] last:rounded-r-[5px] transition-opacity duration-150"
        :class="[
          seg.view ? 'cursor-pointer' : 'cursor-default',
          hoveredKey && hoveredKey !== seg.key ? 'opacity-35' : 'opacity-100',
        ]"
        :style="{ width: `${barWidth(seg.bytes)}%`, backgroundColor: seg.color }"
      />
    </div>

    <div class="flex flex-wrap gap-x-5 gap-y-2 mt-3.5" @mouseleave="hoveredKey = null">
      <button
        v-for="seg in segments"
        :key="seg.key"
        type="button"
        :disabled="!seg.view"
        @mouseenter="hoveredKey = seg.key"
        @click="seg.view && setView(seg.view)"
        class="flex items-center gap-2 text-[12px] rounded px-1.5 py-0.5 -mx-1.5 transition-colors duration-100"
        :class="[
          seg.view ? 'cursor-pointer' : 'cursor-default',
          hoveredKey === seg.key ? 'bg-[var(--surface-active)]' : 'hover:bg-[var(--surface-hover)]',
        ]"
      >
        <span
          class="w-2.5 h-2.5 rounded-[3px] shrink-0"
          :style="{ backgroundColor: seg.color }"
        />
        <span class="text-[var(--text-secondary)]">{{ seg.label }}</span>
        <span class="font-medium tabular-nums text-[var(--text)]">{{ formatBytes(seg.bytes) }}</span>
        <span class="text-[11px] tabular-nums text-[var(--text-muted)]">({{ pctValue(seg.bytes) }})</span>
      </button>
    </div>
  </div>
</template>
