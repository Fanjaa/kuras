<script setup lang="ts">
import { computed, ref } from "vue";
import { formatBytes } from "../lib/format";
import { useKuras, type NavView } from "../stores/kuras";
import { useI18n } from "../lib/i18n";

const { state, setView } = useKuras();
const { t } = useI18n();
const hoveredKey = ref<string | null>(null);

const emit = defineEmits<{
  openGuide: [];
}>();

interface Segment {
  key: string;
  label: string;
  bytes: number;
  color: string;
  view?: NavView;
  onClick?: () => void;
  hideInLegend?: boolean;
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
      const lockedBytes = sumRole(["System", "VM", "Preboot", "Recovery", "Update", "xART", "Hardware", "iSCPreboot"]);

      const list: Segment[] = [
        { key: "data", label: t("segDataApps"), bytes: dataBytes, color: "#3b82f6", view: "files" },
        { key: "sys_locked", label: t("segSystemLocked"), bytes: lockedBytes, color: "#64748b", onClick: () => emit("openGuide") },
        { key: "free", label: t("segFree"), bytes: disk.available_bytes, color: "transparent", hideInLegend: true },
      ];
      return list.filter((s) => s.bytes > 0);
    }

    return [
      { key: "used", label: t("used"), bytes: disk.used_bytes, color: "#3b82f6" },
      { key: "free", label: t("segFree"), bytes: disk.available_bytes, color: "transparent", hideInLegend: true },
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
    { key: "system", label: t("segCacheSys"), bytes: sysBytes, color: "#0d9488", view: "smart_clean" },
    { key: "dev", label: t("navDev"), bytes: devBytes, color: "#3b82f6", view: "dev" },
    { key: "files", label: t("navFiles"), bytes: filesBytes, color: "#d97706", view: "files" },
    { key: "apps", label: t("segApps"), bytes: appsBytes, color: "#8b5cf6", view: "apps" },
    { key: "sys_locked", label: t("segSystemLocked"), bytes: osAndVmBytes, color: "#64748b", onClick: () => emit("openGuide") },
    { key: "other", label: t("segOther"), bytes: otherData, color: "#71717a", view: "files" },
    { key: "free", label: t("segFree"), bytes: disk.available_bytes, color: "transparent", hideInLegend: true },
  ];
  return list.filter((s) => s.bytes > 0);
});

const legendSegments = computed(() => segments.value.filter((s) => !s.hideInLegend));

const hoveredSegment = computed(() =>
  hoveredKey.value ? legendSegments.value.find((s) => s.key === hoveredKey.value) ?? null : null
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

function handleSegmentClick(seg: Segment) {
  if (seg.onClick) {
    seg.onClick();
  } else if (seg.view) {
    setView(seg.view);
  }
}
</script>

<template>
  <div class="space-y-3">
    <div
      class="h-3.5 w-full rounded-full overflow-hidden flex gap-[2px] bg-[var(--bar-track)] border border-[var(--border)] p-[2px]"
      @mouseleave="hoveredKey = null"
    >
      <button
        v-for="seg in segments"
        :key="seg.key"
        type="button"
        :disabled="!seg.view && !seg.onClick"
        :aria-label="`${seg.label} ${formatBytes(seg.bytes)}`"
        @mouseenter="hoveredKey = seg.hideInLegend ? null : seg.key"
        @focus="hoveredKey = seg.hideInLegend ? null : seg.key"
        @blur="hoveredKey = null"
        @click="handleSegmentClick(seg)"
        class="h-full first:rounded-l-full last:rounded-r-full transition-opacity duration-150"
        :class="[
          seg.view || seg.onClick ? 'cursor-pointer' : 'cursor-default',
          hoveredKey && hoveredKey !== seg.key && !seg.hideInLegend ? 'opacity-35' : 'opacity-100',
        ]"
        :style="{ width: `${barWidth(seg.bytes)}%`, backgroundColor: seg.color }"
      />
    </div>

    <div class="flex flex-wrap items-center justify-between gap-x-5 gap-y-2" @mouseleave="hoveredKey = null">
      <div class="flex flex-wrap gap-x-4 gap-y-1.5">
        <button
          v-for="seg in legendSegments"
          :key="seg.key"
          type="button"
          :disabled="!seg.view && !seg.onClick"
          @mouseenter="hoveredKey = seg.key"
          @click="handleSegmentClick(seg)"
          class="flex items-center gap-1.5 text-[12px] rounded px-1.5 py-0.5 -mx-1.5 transition-colors duration-100"
          :class="[
            seg.view || seg.onClick ? 'cursor-pointer' : 'cursor-default',
            hoveredKey === seg.key && (seg.view || seg.onClick)
              ? 'bg-[var(--surface-active)]'
              : seg.view || seg.onClick
                ? 'hover:bg-[var(--surface-hover)]'
                : '',
          ]"
        >
          <span
            class="w-2 h-2 rounded-full shrink-0"
            :style="{ backgroundColor: seg.color }"
          />
          <span class="text-[var(--text-secondary)]">{{ seg.label }}</span>
          <span class="font-medium tabular-nums text-[var(--text)]">{{ formatBytes(seg.bytes) }}</span>
          <span class="text-[11px] tabular-nums text-[var(--text-muted)]">{{ pctValue(seg.bytes) }}</span>
        </button>
      </div>

      <div v-if="hoveredSegment" class="text-[11px] text-[var(--text-muted)] tabular-nums shrink-0">
        {{ hoveredSegment.label }} · {{ formatBytes(hoveredSegment.bytes) }} ({{ pctValue(hoveredSegment.bytes) }})
      </div>
    </div>
  </div>
</template>
