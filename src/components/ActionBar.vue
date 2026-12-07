<script setup lang="ts">
import { Eye, Trash2, X } from "lucide-vue-next";
import { formatBytes } from "../lib/format";
import { useKuras } from "../stores/kuras";

const { state, selectedStats, clearSelection, previewClean } = useKuras();

function toggleMode() {
  state.cleanMode = state.cleanMode === "trash" ? "permanent" : "trash";
}
</script>

<template>
  <Transition
    enter-active-class="transition duration-150 ease-out"
    enter-from-class="translate-y-4 opacity-0"
    enter-to-class="translate-y-0 opacity-100"
    leave-active-class="transition duration-100 ease-in"
    leave-from-class="translate-y-0 opacity-100"
    leave-to-class="translate-y-4 opacity-0"
  >
    <div
      v-if="selectedStats.count > 0"
      class="sticky bottom-0 z-20 border-t border-[var(--border)] bg-[var(--surface-elevated)]/95 backdrop-blur-md px-7 py-3 flex flex-wrap items-center justify-between gap-3"
    >
      <div class="flex items-center gap-4">
        <div>
          <div class="text-[13px] font-semibold text-[var(--text)] tabular-nums">
            {{ selectedStats.count }} item dipilih · {{ formatBytes(selectedStats.bytes) }}
          </div>
          <div class="text-[11px] text-[var(--text-muted)]">
            Estimasi ruang yang akan dibebaskan
          </div>
        </div>

        <button
          type="button"
          @click="clearSelection"
          class="inline-flex items-center gap-1 text-[12px] text-[var(--text-muted)] hover:text-[var(--text)] cursor-pointer"
        >
          <X class="w-3.5 h-3.5" />
          Batal pilih
        </button>
      </div>

      <div class="flex items-center gap-3">
        <label class="inline-flex items-center gap-2 text-[12px] text-[var(--text-secondary)] cursor-pointer select-none">
          <button
            type="button"
            role="switch"
            :aria-checked="state.cleanMode === 'trash'"
            @click="toggleMode"
            class="w-8 h-[18px] rounded-full transition-colors relative p-0.5 cursor-pointer"
            :class="state.cleanMode === 'trash' ? 'bg-[var(--accent)]' : 'bg-[var(--danger)]'"
          >
            <span
              class="block w-3.5 h-3.5 rounded-full bg-white transition-transform shadow-xs"
              :class="state.cleanMode === 'trash' ? 'translate-x-3.5' : 'translate-x-0'"
            />
          </button>
          <span>{{ state.cleanMode === "trash" ? "Move to Trash" : "Permanent Delete" }}</span>
        </label>

        <button
          type="button"
          :disabled="state.cleaning"
          @click="previewClean"
          class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg border border-[var(--border-strong)] bg-[var(--bg)] hover:bg-[var(--surface-hover)] text-[12px] font-medium text-[var(--text)] cursor-pointer disabled:opacity-50"
        >
          <Eye class="w-3.5 h-3.5" />
          Preview
        </button>

        <button
          type="button"
          :disabled="state.cleaning"
          @click="state.confirmOpen = true"
          class="inline-flex items-center gap-1.5 px-3.5 py-1.5 rounded-lg text-[12px] font-medium text-white cursor-pointer disabled:opacity-50"
          :class="
            state.cleanMode === 'permanent'
              ? 'bg-[var(--danger)] hover:opacity-90'
              : 'bg-[var(--accent)] hover:bg-[var(--accent-hover)]'
          "
        >
          <Trash2 class="w-3.5 h-3.5" />
          Clean Selected
        </button>
      </div>
    </div>
  </Transition>
</template>
