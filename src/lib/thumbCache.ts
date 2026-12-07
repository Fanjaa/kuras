import { readImagePreview } from "./ipc";

const MAX_CACHE_ENTRIES = 120;
const MAX_CONCURRENT_LOADS = 4;

const cache = new Map<string, string>();
let activeLoads = 0;
const waitQueue: Array<() => void> = [];

function acquireSlot(): Promise<void> {
  if (activeLoads < MAX_CONCURRENT_LOADS) {
    activeLoads++;
    return Promise.resolve();
  }
  return new Promise((resolve) => {
    waitQueue.push(() => {
      activeLoads++;
      resolve();
    });
  });
}

function releaseSlot() {
  activeLoads = Math.max(0, activeLoads - 1);
  const next = waitQueue.shift();
  if (next) next();
}

function touchCache(key: string, val: string) {
  if (cache.has(key)) {
    cache.delete(key);
  } else if (cache.size >= MAX_CACHE_ENTRIES) {
    const oldest = cache.keys().next().value;
    if (oldest !== undefined) cache.delete(oldest);
  }
  cache.set(key, val);
}

export async function loadThumbCached(path: string): Promise<string | null> {
  const cached = cache.get(path);
  if (cached) {
    touchCache(path, cached);
    return cached;
  }

  await acquireSlot();
  try {
    const recheck = cache.get(path);
    if (recheck) {
      touchCache(path, recheck);
      return recheck;
    }
    const dataUrl = await readImagePreview(path);
    touchCache(path, dataUrl);
    return dataUrl;
  } catch {
    return null;
  } finally {
    releaseSlot();
  }
}

export function clearThumbCache() {
  cache.clear();
}
