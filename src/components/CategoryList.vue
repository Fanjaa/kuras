<script setup lang="ts">
import { computed, ref, watchEffect } from "vue";
import { ChevronDown, ChevronRight } from "lucide-vue-next";
import type { Category } from "../lib/types";
import { formatBytes } from "../lib/format";
import { useKuras } from "../stores/kuras";
import { formatCategoryText, useI18n } from "../lib/i18n";
import CheckBox from "./CheckBox.vue";
import ItemRow from "./ItemRow.vue";

const props = defineProps<{
  categories: Category[];
  safetyFilter?: "all" | "safe" | "review_required";
  searchQuery?: string;
}>();

const { state, toggleCategory } = useKuras();
const { t, locale } = useI18n();
const openMap = ref<Record<string, boolean>>({});
const catLimitMap = ref<Record<string, number>>({});
const CAT_PAGE = 80;

function catLimit(id: string): number {
  return catLimitMap.value[id] ?? CAT_PAGE;
}

function showMoreInCat(id: string, total: number) {
  catLimitMap.value[id] = Math.min(total, catLimit(id) + CAT_PAGE);
}

const filteredCategories = computed(() => {
  const sf = props.safetyFilter ?? "all";
  const q = (props.searchQuery ?? "").trim().toLowerCase();
  return props.categories
    .map((cat) => {
      const items = cat.items.filter((item) => {
        if (sf !== "all" && item.safety !== sf) return false;
        if (q && !item.name.toLowerCase().includes(q) && !item.path.toLowerCase().includes(q)) {
          return false;
        }
        return true;
      });
      return {
        ...cat,
        items,
        total_bytes: items.reduce((s, i) => s + i.size, 0),
        safe_bytes: items.filter((i) => i.safety === "safe").reduce((s, i) => s + i.size, 0),
      };
    })
    .filter((cat) => cat.items.length > 0);
});

watchEffect(() => {
  if (state.categoryFilter) {
    openMap.value[state.categoryFilter] = true;
  } else if (filteredCategories.value.length === 1) {
    openMap.value[filteredCategories.value[0].id] = true;
  }
});

function isOpen(id: string): boolean {
  return !!openMap.value[id];
}

function toggleOpen(id: string) {
  openMap.value[id] = !openMap.value[id];
}

function maxBytes(cat: Category): number {
  return cat.items.reduce((m, i) => Math.max(m, i.size), 0);
}

function catSelection(cat: Category) {
  let count = 0;
  let bytes = 0;
  let safeCount = 0;
  let selectedSafeCount = 0;
  for (const item of cat.items) {
    const isSafe = item.safety === "safe";
    const isSelected = state.selectedIds.has(item.id);
    if (isSafe) safeCount++;
    if (isSelected) {
      count++;
      bytes += item.size;
      if (isSafe) selectedSafeCount++;
    }
  }
  const allSafeSelected = safeCount > 0 && selectedSafeCount === safeCount;
  const indeterminate = !allSafeSelected && count > 0;
  return { count, bytes, safeCount, allSafeSelected, indeterminate };
}
</script>

<template>
  <div class="border-y border-[var(--border)] divide-y divide-[var(--border)]">
    <div
      v-if="filteredCategories.length === 0"
      class="py-10 text-center text-[var(--text-muted)]"
    >
      {{ t("nothingMatches") }}
    </div>

    <div
      v-for="cat in filteredCategories"
      :key="cat.id"
    >
      <div class="flex items-center justify-between gap-3 py-3 px-2 -mx-2 rounded-lg hover:bg-[var(--surface-hover)] transition-colors duration-100">
        <div class="flex items-center gap-2.5 min-w-0 flex-1">
          <CheckBox
            :checked="catSelection(cat).allSafeSelected"
            :indeterminate="catSelection(cat).indeterminate"
            :disabled="catSelection(cat).safeCount === 0 && catSelection(cat).count === 0"
            @toggle="toggleCategory(cat)"
          />
          <button
            type="button"
            @click="toggleOpen(cat.id)"
            class="flex items-center gap-2 min-w-0 text-left flex-1 cursor-pointer"
          >
            <component
              :is="isOpen(cat.id) ? ChevronDown : ChevronRight"
              class="w-4 h-4 text-[var(--text-muted)] shrink-0"
            />
            <div class="min-w-0">
              <div class="flex items-center gap-2 flex-wrap">
                <h3 class="font-medium text-[var(--text)]">{{ formatCategoryText(cat, locale).title }}</h3>
                <span class="text-[11px] text-[var(--text-muted)] tabular-nums">
                  {{ cat.items.length }} item
                </span>
                <span
                  v-if="catSelection(cat).count > 0"
                  class="text-[11px] font-medium px-1.5 py-0.5 rounded bg-[var(--accent-soft)] text-[var(--accent)] tabular-nums"
                >
                  {{ catSelection(cat).count }} {{ t("selectedCountSuffix") }} · {{ formatBytes(catSelection(cat).bytes) }}
                </span>
              </div>
              <p class="text-[12px] text-[var(--text-muted)] truncate mt-0.5">
                {{ formatCategoryText(cat, locale).description }}
              </p>
            </div>
          </button>
        </div>

        <div class="flex items-center gap-3 shrink-0">
          <span
            v-if="cat.safe_bytes > 0"
            class="text-[11px] text-[var(--text-muted)] tabular-nums"
          >
            {{ formatBytes(cat.safe_bytes) }} {{ t("badgeSafe").toLowerCase() }}
          </span>
          <span class="font-semibold tabular-nums text-[var(--text)] w-20 text-right">
            {{ formatBytes(cat.total_bytes) }}
          </span>
        </div>
      </div>

      <div v-if="isOpen(cat.id)" class="border-t border-[var(--border)]">
        <ItemRow
          v-for="item in cat.items.slice(0, catLimit(cat.id))"
          :key="item.id"
          :item="item"
          :max-bytes="maxBytes(cat)"
        />
        <div
          v-if="cat.items.length > catLimit(cat.id)"
          class="py-2.5 text-center border-t border-[var(--border)]"
        >
          <button
            type="button"
            @click="showMoreInCat(cat.id, cat.items.length)"
            class="text-[12px] text-[var(--text-muted)] hover:text-[var(--text)] cursor-pointer tabular-nums"
          >
            +{{ cat.items.length - catLimit(cat.id) }} more
          </button>
        </div>
      </div>
    </div>
  </div>
</template>
