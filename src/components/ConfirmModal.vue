<script setup lang="ts">
import { ref, watch } from "vue";
import { AlertTriangle, Trash2 } from "lucide-vue-next";
import { formatBytes } from "../lib/format";
import { useKuras } from "../stores/kuras";

const { state, selectedStats, executeClean } = useKuras();
const permanentAck = ref(false);

watch(
  () => state.confirmOpen,
  (open) => {
    if (open) permanentAck.value = false;
  }
);
</script>

<template>
  <div
    v-if="state.confirmOpen"
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/40 p-4"
    @click.self="state.confirmOpen = false"
  >
    <div class="w-full max-w-md rounded-lg border border-[var(--border)] bg-[var(--surface)] p-5 shadow-lg">
      <div class="flex items-start gap-3">
        <div
          class="p-2 rounded-md shrink-0"
          :class="
            state.cleanMode === 'permanent'
              ? 'bg-[var(--danger-soft)] text-[var(--danger)]'
              : 'bg-[var(--accent-soft)] text-[var(--accent)]'
          "
        >
          <AlertTriangle v-if="state.cleanMode === 'permanent'" class="w-4 h-4" />
          <Trash2 v-else class="w-4 h-4" />
        </div>
        <div class="min-w-0">
          <h3 class="text-[14px] font-semibold text-[var(--text)]">
            {{
              state.cleanMode === "permanent"
                ? "Konfirmasi Hapus Permanen"
                : "Pindahkan Item ke Trash?"
            }}
          </h3>
          <p class="text-[12px] text-[var(--text-muted)] mt-1">
            <span class="font-medium text-[var(--text)] tabular-nums">
              {{ selectedStats.count }} item ({{ formatBytes(selectedStats.bytes) }})
            </span>
            {{
              state.cleanMode === "permanent"
                ? "akan dihapus secara permanen dan tidak bisa di-undo."
                : "akan dipindahkan ke Trash sehingga masih bisa dikembalikan jika perlu."
            }}
          </p>
        </div>
      </div>

      <div
        v-if="selectedStats.hasReview"
        class="mt-3 px-3 py-2 rounded bg-[var(--review-soft)] text-[var(--review)] text-[12px]"
      >
        Termasuk item berlabel Review (Downloads, file besar, aplikasi, atau proyek aktif).
      </div>

      <label
        v-if="state.cleanMode === 'permanent'"
        class="mt-3 flex items-center gap-2 text-[12px] text-[var(--text)] cursor-pointer select-none"
      >
        <input
          v-model="permanentAck"
          type="checkbox"
          class="w-3.5 h-3.5 accent-[var(--danger)]"
        />
        <span>Saya sadar penghapusan permanen tidak dapat dibatalkan.</span>
      </label>

      <div class="mt-5 flex justify-end gap-2">
        <button
          type="button"
          @click="state.confirmOpen = false"
          class="px-3 py-1.5 rounded-md border border-[var(--border)] text-[12px] font-medium text-[var(--text)] hover:bg-[var(--surface-subtle)] cursor-pointer"
        >
          Batal
        </button>
        <button
          type="button"
          :disabled="state.cleaning || (state.cleanMode === 'permanent' && !permanentAck)"
          @click="executeClean(state.cleanMode === 'permanent')"
          class="px-3.5 py-1.5 rounded-md text-[12px] font-medium text-white cursor-pointer disabled:opacity-50"
          :class="
            state.cleanMode === 'permanent'
              ? 'bg-[var(--danger)]'
              : 'bg-[var(--accent)] hover:bg-[var(--accent-hover)]'
          "
        >
          {{ state.cleaning ? "Memproses..." : "Ya, Bersihkan" }}
        </button>
      </div>
    </div>
  </div>
</template>
