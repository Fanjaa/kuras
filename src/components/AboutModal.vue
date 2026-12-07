<script setup lang="ts">
import { ExternalLink, X } from "lucide-vue-next";
import { openUrl } from "@tauri-apps/plugin-opener";
import { useKuras } from "../stores/kuras";
import { useI18n } from "../lib/i18n";

const { state } = useKuras();
const { t } = useI18n();

async function openPortfolio() {
  try {
    await openUrl("https://fanja.web.id");
  } catch {
    window.open("https://fanja.web.id", "_blank", "noopener,noreferrer");
  }
}
</script>

<template>
  <div
    v-if="state.aboutOpen"
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/45 p-4"
    @click.self="state.aboutOpen = false"
  >
    <div class="w-full max-w-sm rounded-2xl border border-[var(--border-strong)] bg-[var(--surface-elevated)] p-6 shadow-xl relative">
      <button
        type="button"
        @click="state.aboutOpen = false"
        :aria-label="t('close')"
        class="absolute top-4 right-4 p-1 rounded-md text-[var(--text-muted)] hover:text-[var(--text)] hover:bg-[var(--surface-hover)] cursor-pointer"
      >
        <X class="w-4 h-4" />
      </button>

      <div class="flex flex-col items-center text-center">
        <img
          src="/kuras-icon.png"
          alt="Kuras"
          class="w-16 h-16 rounded-2xl shadow-sm"
        />
        <h2 class="mt-3 text-[17px] font-semibold tracking-tight text-[var(--text)]">
          Kuras
        </h2>
        <span class="text-[11px] text-[var(--text-muted)] tabular-nums mt-0.5">
          {{ t("version") }} 0.1.1
        </span>
        <p class="text-[12px] text-[var(--text-secondary)] mt-2">
          {{ t("aboutTagline") }}
        </p>
      </div>

      <div class="mt-5 border-t border-[var(--border)] divide-y divide-[var(--border)] text-[12px]">
        <div class="py-2.5 flex items-center justify-between">
          <span class="text-[var(--text-muted)]">{{ t("developedBy") }}</span>
          <span class="font-medium text-[var(--text)]">Fanja</span>
        </div>
        <div class="py-2.5 flex items-center justify-between">
          <span class="text-[var(--text-muted)]">{{ t("website") }}</span>
          <button
            type="button"
            @click="openPortfolio"
            class="inline-flex items-center gap-1 font-medium text-[var(--accent)] hover:underline cursor-pointer"
          >
            <span>fanja.web.id</span>
            <ExternalLink class="w-3 h-3" />
          </button>
        </div>
        <div class="py-2.5 flex items-center justify-between">
          <span class="text-[var(--text-muted)]">{{ t("principle") }}</span>
          <span class="text-[var(--text-secondary)]">Zero Auto-Delete</span>
        </div>
      </div>

      <div class="mt-4 text-center text-[11px] text-[var(--text-muted)]">
        © {{ new Date().getFullYear() }} Fanja
      </div>
    </div>
  </div>
</template>
