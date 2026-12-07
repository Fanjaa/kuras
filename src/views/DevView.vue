<script setup lang="ts">
import { computed, ref } from "vue";
import { ChevronDown, ChevronRight, Lock, ShieldCheck } from "lucide-vue-next";
import CategoryList from "../components/CategoryList.vue";
import CheckBox from "../components/CheckBox.vue";
import CleanupToolbar from "../components/CleanupToolbar.vue";
import ItemRow from "../components/ItemRow.vue";
import { formatBytes } from "../lib/format";
import type { Item } from "../lib/types";
import { useKuras } from "../stores/kuras";
import { useI18n } from "../lib/i18n";
import { useWindowedList } from "../lib/useWindowedList";

const { state, itemMap, toggleItem, toggleGroupSafe, selectSafeItems } = useKuras();
const { t } = useI18n();

const cacheCategories = computed(() => {
  if (!state.report) return [];
  return state.report.categories.filter(
    (c) =>
      (c.id === "package_caches" || c.id === "xcode_data") &&
      (!state.categoryFilter || c.id === state.categoryFilter)
  );
});

const devArtifactsCat = computed(() =>
  state.report?.categories.find((c) => c.id === "dev_artifacts")
);

const oldProjects = computed(() =>
  (devArtifactsCat.value?.items ?? []).filter((i) => !i.project?.active)
);

const activeProjects = computed(() =>
  (devArtifactsCat.value?.items ?? []).filter((i) => i.project?.active)
);

const oldProjectsBytes = computed(() =>
  oldProjects.value.reduce((s, i) => s + i.size, 0)
);

const {
  visibleItems: visibleOldProjects,
  hasMore: hasMoreOldProjects,
  remainingCount: remainingOldProjects,
  loadMore: loadMoreOldProjects,
  sentinelRef: oldProjectsSentinel,
} = useWindowedList(oldProjects, 80);

const {
  visibleItems: visibleActiveProjects,
  hasMore: hasMoreActiveProjects,
  remainingCount: remainingActiveProjects,
  loadMore: loadMoreActiveProjects,
  sentinelRef: activeProjectsSentinel,
} = useWindowedList(activeProjects, 80);

const dockerCat = computed(() =>
  state.report?.categories.find((c) => c.id === "docker")
);

const openDocker = ref<Record<string, boolean>>({
  images: false,
  containers: false,
  volumes: false,
});

function toggleSection(key: string) {
  openDocker.value[key] = !openDocker.value[key];
}

const unusedImages = computed(() =>
  (state.report?.docker?.images ?? []).filter((i) => !i.in_use && i.item_id)
);

const stoppedContainers = computed(() =>
  (state.report?.docker?.containers ?? []).filter((c) => !c.running && c.item_id)
);

const buildCacheItem = computed(() =>
  dockerCat.value?.items.find(
    (i) => i.kind.type === "command" && i.kind.action.kind === "docker_builder_prune"
  )
);

function groupSelection(items: Item[]) {
  let count = 0;
  let bytes = 0;
  let safeCount = 0;
  let selectedSafeCount = 0;
  for (const item of items) {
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

const unusedImageItems = computed<Item[]>(() =>
  unusedImages.value
    .map((i) => (i.item_id ? itemMap.value.get(i.item_id) : undefined))
    .filter((i): i is Item => !!i)
);

const stoppedContainerItems = computed<Item[]>(() =>
  stoppedContainers.value
    .map((c) => (c.item_id ? itemMap.value.get(c.item_id) : undefined))
    .filter((i): i is Item => !!i)
);

const devSafeItems = computed(() => [
  ...cacheCategories.value.flatMap((c) => c.items.filter((i) => i.safety === "safe")),
  ...(dockerCat.value?.items.filter((i) => i.safety === "safe") ?? []),
  ...oldProjects.value.filter((i) => i.safety === "safe"),
]);

const devSafeBytes = computed(() =>
  devSafeItems.value.reduce((s, i) => s + i.size, 0)
);

const imagesSel = computed(() => groupSelection(unusedImageItems.value));
const containersSel = computed(() => groupSelection(stoppedContainerItems.value));
const oldProjectsSel = computed(() => groupSelection(oldProjects.value));
const activeProjectsSel = computed(() => groupSelection(activeProjects.value));

function rowBytes(kind: string): number {
  return state.report?.docker?.rows.find((r) => r.kind === kind)?.size_bytes ?? 0;
}
</script>

<template>
  <div class="space-y-6">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h1 class="text-[18px] font-semibold tracking-tight text-[var(--text)]">{{ t("navDev") }}</h1>
        <p class="text-[12px] text-[var(--text-muted)] mt-0.5">
          {{ t("devSub") }}
        </p>
      </div>
      <CleanupToolbar
        scope="dev"
        :safe-count="devSafeItems.length"
        :safe-bytes="devSafeBytes"
        @select-safe="selectSafeItems(devSafeItems)"
      />
    </div>

    <!-- Interactive Docker Explorer -->
    <section v-if="state.report?.docker" class="space-y-2.5">
      <div class="flex flex-wrap items-baseline justify-between gap-2">
        <div class="flex items-center gap-2">
          <h2 class="text-[13px] font-semibold text-[var(--text)]">{{ t("dockerExplorer") }}</h2>
          <span v-if="state.report.docker.message" class="text-[12px] text-[var(--text-muted)]">
            ({{ state.report.docker.message }})
          </span>
        </div>
        <div
          v-if="state.report.docker.disk_image_allocated !== null"
          class="text-[12px] text-[var(--text-muted)] tabular-nums"
        >
          {{ t("diskImage") }}:
          <span class="font-medium text-[var(--text)]">
            {{ formatBytes(state.report.docker.disk_image_allocated!) }}
          </span>
          <span v-if="state.report.docker.disk_image_apparent">
            ({{ t("max") }} {{ formatBytes(state.report.docker.disk_image_apparent) }})
          </span>
        </div>
      </div>

      <div
        v-if="state.report.docker.daemon_running"
        class="border-y border-[var(--border)] divide-y divide-[var(--border)]"
      >
        <!-- Images -->
        <div v-if="state.report.docker.images.length > 0 || rowBytes('Images') > 0">
          <div class="flex items-center justify-between gap-3 px-4 py-3 hover:bg-[var(--surface-hover)]">
            <div class="flex items-center gap-2.5 min-w-0 flex-1">
              <CheckBox
                :checked="imagesSel.allSafeSelected"
                :indeterminate="imagesSel.indeterminate"
                :disabled="imagesSel.safeCount === 0 && imagesSel.count === 0"
                @toggle="toggleGroupSafe(unusedImageItems)"
              />
              <button
                type="button"
                @click="toggleSection('images')"
                class="flex items-center gap-2 min-w-0 flex-1 text-left cursor-pointer"
              >
                <component
                  :is="openDocker.images ? ChevronDown : ChevronRight"
                  class="w-4 h-4 text-[var(--text-muted)] shrink-0"
                />
                <div class="min-w-0">
                  <div class="flex items-center gap-2 flex-wrap">
                    <span class="font-medium text-[var(--text)]">{{ t("images") }}</span>
                    <span class="text-[11px] text-[var(--text-muted)] tabular-nums">
                      {{ state.report.docker.images.length }} total · {{ unusedImages.length }} {{ t("unused") }}
                    </span>
                    <span
                      v-if="imagesSel.count > 0"
                      class="text-[11px] font-medium px-1.5 py-0.5 rounded bg-[var(--accent-soft)] text-[var(--accent)] tabular-nums"
                    >
                      {{ imagesSel.count }} {{ t("selectedCountSuffix") }} · {{ formatBytes(imagesSel.bytes) }}
                    </span>
                  </div>
                </div>
              </button>
            </div>
            <span class="w-20 text-right font-semibold tabular-nums text-[var(--text)] shrink-0">
              {{ formatBytes(rowBytes('Images')) }}
            </span>
          </div>

          <div v-if="openDocker.images" class="border-t border-[var(--border)] divide-y divide-[var(--border)] bg-[var(--surface-elevated)]">
            <div
              v-for="img in state.report.docker.images"
              :key="img.id + img.repository + img.tag"
              class="flex items-center justify-between gap-3 px-4 pl-10 py-2 text-[12px]"
            >
              <div class="flex items-center gap-3 min-w-0">
                <CheckBox
                  v-if="img.item_id"
                  :checked="state.selectedIds.has(img.item_id)"
                  @toggle="toggleItem(img.item_id)"
                />
                <Lock v-else class="w-3.5 h-3.5 text-[var(--text-muted)] shrink-0" :title="t('inUseContainer')" />
                <div class="min-w-0">
                  <div class="flex items-center gap-2">
                    <span class="font-medium text-[var(--text)] truncate">
                      {{ img.repository }}<template v-if="img.tag && img.tag !== '<none>'">:{{ img.tag }}</template>
                    </span>
                    <span class="font-mono text-[11px] text-[var(--text-muted)]">{{ img.id.slice(0, 12) }}</span>
                  </div>
                  <div class="text-[11px] text-[var(--text-muted)]">{{ img.created_since }}</div>
                </div>
              </div>
              <div class="flex items-center gap-3 shrink-0">
                <span
                  class="inline-flex items-center gap-1.5 text-[11px] font-medium"
                  :class="img.in_use ? 'text-[var(--text-muted)]' : 'text-[var(--review)]'"
                >
                  <span
                    class="w-1.5 h-1.5 rounded-full shrink-0"
                    :class="img.in_use ? 'bg-[var(--text-muted)]' : 'bg-[var(--review)]'"
                  />
                  {{ img.in_use ? t("inUse") : t("badgeReview") }}
                </span>
                <span class="w-20 text-right font-medium tabular-nums text-[var(--text)]">
                  {{ formatBytes(img.size_bytes) }}
                </span>
              </div>
            </div>
          </div>
        </div>

        <!-- Containers -->
        <div v-if="state.report.docker.containers.length > 0 || rowBytes('Containers') > 0">
          <div class="flex items-center justify-between gap-3 px-4 py-3 hover:bg-[var(--surface-hover)]">
            <div class="flex items-center gap-2.5 min-w-0 flex-1">
              <CheckBox
                :checked="containersSel.allSafeSelected"
                :indeterminate="containersSel.indeterminate"
                :disabled="containersSel.safeCount === 0 && containersSel.count === 0"
                @toggle="toggleGroupSafe(stoppedContainerItems)"
              />
              <button
                type="button"
                @click="toggleSection('containers')"
                class="flex items-center gap-2 min-w-0 flex-1 text-left cursor-pointer"
              >
                <component
                  :is="openDocker.containers ? ChevronDown : ChevronRight"
                  class="w-4 h-4 text-[var(--text-muted)] shrink-0"
                />
                <div class="min-w-0">
                  <div class="flex items-center gap-2 flex-wrap">
                    <span class="font-medium text-[var(--text)]">{{ t("containers") }}</span>
                    <span class="text-[11px] text-[var(--text-muted)] tabular-nums">
                      {{ state.report.docker.containers.length }} total · {{ stoppedContainers.length }} {{ t("stopped") }}
                    </span>
                    <span
                      v-if="containersSel.count > 0"
                      class="text-[11px] font-medium px-1.5 py-0.5 rounded bg-[var(--accent-soft)] text-[var(--accent)] tabular-nums"
                    >
                      {{ containersSel.count }} {{ t("selectedCountSuffix") }} · {{ formatBytes(containersSel.bytes) }}
                    </span>
                  </div>
                </div>
              </button>
            </div>
            <span class="w-20 text-right font-semibold tabular-nums text-[var(--text)] shrink-0">
              {{ formatBytes(rowBytes('Containers')) }}
            </span>
          </div>

          <div v-if="openDocker.containers" class="border-t border-[var(--border)] divide-y divide-[var(--border)] bg-[var(--surface-elevated)]">
            <div
              v-for="c in state.report.docker.containers"
              :key="c.id"
              class="flex items-center justify-between gap-3 px-4 pl-10 py-2 text-[12px]"
            >
              <div class="flex items-center gap-3 min-w-0">
                <CheckBox
                  v-if="c.item_id"
                  :checked="state.selectedIds.has(c.item_id)"
                  @toggle="toggleItem(c.item_id)"
                />
                <Lock v-else class="w-3.5 h-3.5 text-[var(--safe)] shrink-0" :title="t('runningContainer')" />
                <div class="min-w-0">
                  <div class="font-medium text-[var(--text)] truncate">{{ c.name }}</div>
                  <div class="text-[11px] text-[var(--text-muted)] truncate">
                    {{ c.image }} · {{ c.status }}
                  </div>
                </div>
              </div>
              <div class="flex items-center gap-3 shrink-0">
                <span
                  class="inline-flex items-center gap-1.5 text-[11px] font-medium"
                  :class="c.running ? 'text-[var(--safe)]' : 'text-[var(--review)]'"
                >
                  <span
                    class="w-1.5 h-1.5 rounded-full shrink-0"
                    :class="c.running ? 'bg-[var(--safe)]' : 'bg-[var(--review)]'"
                  />
                  {{ c.running ? t("active") : t("stoppedLabel") }}
                </span>
                <span class="w-20 text-right font-medium tabular-nums text-[var(--text)]">
                  {{ formatBytes(c.size_bytes) }}
                </span>
              </div>
            </div>
          </div>
        </div>

        <!-- Local Volumes (Locked) -->
        <div v-if="state.report.docker.volumes.length > 0 || rowBytes('Local Volumes') > 0">
          <div class="flex items-center justify-between gap-3 px-4 py-3 hover:bg-[var(--surface-hover)]">
            <button
              type="button"
              @click="toggleSection('volumes')"
              class="flex items-center gap-2.5 min-w-0 flex-1 text-left cursor-pointer"
            >
              <component
                :is="openDocker.volumes ? ChevronDown : ChevronRight"
                class="w-4 h-4 text-[var(--text-muted)] shrink-0"
              />
              <div class="flex items-center gap-2 min-w-0">
                <span class="font-medium text-[var(--text)]">{{ t("localVolumes") }}</span>
                <span class="inline-flex items-center gap-1 text-[var(--text-muted)] text-[11px] font-medium">
                  <ShieldCheck class="w-3.5 h-3.5" />
                  {{ t("locked") }} ({{ state.report.docker.volumes.length }})
                </span>
              </div>
            </button>
            <span class="w-20 text-right font-semibold tabular-nums text-[var(--text)] shrink-0">
              {{ formatBytes(rowBytes('Local Volumes')) }}
            </span>
          </div>

          <div v-if="openDocker.volumes" class="border-t border-[var(--border)] divide-y divide-[var(--border)] bg-[var(--surface-elevated)]">
            <div
              v-for="v in state.report.docker.volumes"
              :key="v.name"
              class="flex items-center justify-between gap-3 px-4 pl-10 py-2 text-[12px]"
            >
              <div class="flex items-center gap-2.5 min-w-0">
                <Lock class="w-3.5 h-3.5 text-[var(--text-muted)] shrink-0" />
                <span class="font-mono text-[11px] text-[var(--text-secondary)] truncate">{{ v.name }}</span>
              </div>
              <span class="text-[11px] text-[var(--text-muted)] shrink-0">{{ v.driver }}</span>
            </div>
          </div>
        </div>

        <!-- Build Cache -->
        <div
          v-if="rowBytes('Build Cache') > 0"
          class="flex items-center justify-between gap-3 px-4 py-3 hover:bg-[var(--surface-hover)]"
        >
          <div class="flex items-center gap-3 min-w-0">
            <CheckBox
              v-if="buildCacheItem"
              :checked="state.selectedIds.has(buildCacheItem.id)"
              @toggle="toggleItem(buildCacheItem.id)"
            />
            <span v-else class="w-[15px] shrink-0" />
            <div class="flex items-center gap-2">
              <span class="font-medium text-[var(--text)]">{{ t("buildCache") }}</span>
              <span
                v-if="buildCacheItem"
                class="inline-flex items-center gap-1.5 text-[var(--safe)] text-[11px] font-medium"
              >
                <span class="w-1.5 h-1.5 rounded-full bg-[var(--safe)]" />
                {{ t("badgeSafe") }}
              </span>
            </div>
          </div>
          <span class="w-20 text-right font-semibold tabular-nums text-[var(--text)] shrink-0">
            {{ formatBytes(rowBytes('Build Cache')) }}
          </span>
        </div>
      </div>
    </section>

    <!-- Package Managers & Xcode -->
    <CategoryList :categories="cacheCategories" />

    <!-- Developer Projects: Old (Safe) vs Active (Review) -->
    <section v-if="oldProjects.length > 0" class="space-y-2.5">
      <div class="flex items-center justify-between gap-3">
        <div class="flex items-start gap-2.5">
          <CheckBox
            class="mt-0.5"
            :checked="oldProjectsSel.allSafeSelected"
            :indeterminate="oldProjectsSel.indeterminate"
            :disabled="oldProjectsSel.safeCount === 0 && oldProjectsSel.count === 0"
            @toggle="toggleGroupSafe(oldProjects)"
          />
          <div>
            <div class="flex items-center gap-2 flex-wrap">
              <h2 class="text-[13px] font-semibold text-[var(--text)]">{{ t("oldProjects") }}</h2>
              <span
                v-if="oldProjectsSel.count > 0"
                class="text-[11px] font-medium px-1.5 py-0.5 rounded bg-[var(--accent-soft)] text-[var(--accent)] tabular-nums"
              >
                {{ oldProjectsSel.count }} {{ t("selectedCountSuffix") }} · {{ formatBytes(oldProjectsSel.bytes) }}
              </span>
            </div>
            <p class="text-[12px] text-[var(--text-muted)]">
              {{ t("oldProjectsSub") }}
            </p>
          </div>
        </div>
        <span class="text-[12px] font-semibold tabular-nums text-[var(--text)] shrink-0">
          {{ formatBytes(oldProjectsBytes) }}
        </span>
      </div>
      <div class="border-y border-[var(--border)]">
        <ItemRow
          v-for="item in visibleOldProjects"
          :key="item.id"
          :item="item"
          :max-bytes="oldProjects[0]?.size ?? 0"
        />
        <div v-if="hasMoreOldProjects" :ref="(el) => (oldProjectsSentinel = el as HTMLElement | null)" class="py-3 text-center border-t border-[var(--border)]">
          <button
            type="button"
            @click="loadMoreOldProjects"
            class="text-[12px] text-[var(--text-muted)] hover:text-[var(--text)] cursor-pointer tabular-nums"
          >
            +{{ remainingOldProjects }} more
          </button>
        </div>
      </div>
    </section>

    <section v-if="activeProjects.length > 0" class="space-y-2.5">
      <div>
        <div class="flex items-center gap-2">
          <h2 class="text-[13px] font-semibold text-[var(--text)]">{{ t("activeProjects") }}</h2>
          <span
            v-if="activeProjectsSel.count > 0"
            class="text-[11px] font-medium px-1.5 py-0.5 rounded bg-[var(--accent-soft)] text-[var(--accent)] tabular-nums"
          >
            {{ activeProjectsSel.count }} {{ t("selectedCountSuffix") }} · {{ formatBytes(activeProjectsSel.bytes) }}
          </span>
        </div>
        <p class="text-[12px] text-[var(--text-muted)]">
          {{ t("activeProjectsSub") }}
        </p>
      </div>
      <div class="border-y border-[var(--border)]">
        <ItemRow
          v-for="item in visibleActiveProjects"
          :key="item.id"
          :item="item"
          :max-bytes="activeProjects[0]?.size ?? 0"
        />
        <div v-if="hasMoreActiveProjects" :ref="(el) => (activeProjectsSentinel = el as HTMLElement | null)" class="py-3 text-center border-t border-[var(--border)]">
          <button
            type="button"
            @click="loadMoreActiveProjects"
            class="text-[12px] text-[var(--text-muted)] hover:text-[var(--text)] cursor-pointer tabular-nums"
          >
            +{{ remainingActiveProjects }} more
          </button>
        </div>
      </div>
    </section>
  </div>
</template>
