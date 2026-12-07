import { computed, onMounted, onUnmounted, ref, watch, type Ref } from "vue";

export function useWindowedList<T>(source: Ref<T[]>, pageSize = 80) {
  const limit = ref(pageSize);
  const sentinelRef = ref<HTMLElement | null>(null);
  let observer: IntersectionObserver | null = null;

  watch(
    () => source.value.length,
    (len) => {
      if (len <= pageSize) {
        limit.value = pageSize;
      }
    }
  );

  const visibleItems = computed(() => source.value.slice(0, limit.value));
  const hasMore = computed(() => limit.value < source.value.length);
  const remainingCount = computed(() => Math.max(0, source.value.length - limit.value));

  function loadMore() {
    if (limit.value < source.value.length) {
      limit.value = Math.min(source.value.length, limit.value + pageSize);
    }
  }

  onMounted(() => {
    if (typeof IntersectionObserver === "undefined") return;
    observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((e) => e.isIntersecting)) {
          loadMore();
        }
      },
      { rootMargin: "320px" }
    );
    if (sentinelRef.value) {
      observer.observe(sentinelRef.value);
    }
  });

  watch(sentinelRef, (el, prev) => {
    if (!observer) return;
    if (prev) observer.unobserve(prev);
    if (el) observer.observe(el);
  });

  onUnmounted(() => {
    observer?.disconnect();
    observer = null;
  });

  return {
    visibleItems,
    hasMore,
    remainingCount,
    loadMore,
    sentinelRef,
  };
}
