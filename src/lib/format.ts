export function formatBytes(bytes: number): string {
  const units = ["B", "KB", "MB", "GB", "TB"];
  if (bytes < 1000) return `${bytes} B`;
  let v = bytes;
  let i = 0;
  while (v >= 1000 && i < units.length - 1) {
    v /= 1000;
    i++;
  }
  return v >= 100 ? `${Math.round(v)} ${units[i]}` : `${v.toFixed(1)} ${units[i]}`;
}

export function formatBytesBinary(bytes: number): string {
  const units = ["B", "KiB", "MiB", "GiB", "TiB"];
  if (bytes < 1024) return `${bytes} B`;
  let v = bytes;
  let i = 0;
  while (v >= 1024 && i < units.length - 1) {
    v /= 1024;
    i++;
  }
  return v >= 100 ? `${Math.round(v)} ${units[i]}` : `${v.toFixed(1)} ${units[i]}`;
}

export function formatDate(unixSecs: number | null, locale: "id" | "en" = "id"): string {
  if (!unixSecs) return "—";
  const d = new Date(unixSecs * 1000);
  return d.toLocaleDateString(locale === "id" ? "id-ID" : "en-US", {
    day: "numeric",
    month: "short",
    year: "numeric",
  });
}

export function formatUptime(secs: number | null, locale: "id" | "en" = "id"): string {
  if (!secs) return "—";
  const days = Math.floor(secs / 86400);
  const hours = Math.floor((secs % 86400) / 3600);
  if (locale === "en") {
    if (days === 0) return `${hours}h`;
    if (hours === 0) return `${days}d`;
    return `${days}d ${hours}h`;
  }
  if (days === 0) return `${hours} jam`;
  if (hours === 0) return `${days} hari`;
  return `${days} hari ${hours} jam`;
}

export function formatDuration(ms: number, locale: "id" | "en" = "id"): string {
  if (ms < 1000) return `${Math.round(ms)} ms`;
  const totalSecs = ms / 1000;
  if (totalSecs < 60) {
    return locale === "id" ? `${totalSecs.toFixed(1)} detik` : `${totalSecs.toFixed(1)}s`;
  }
  const secs = Math.round(totalSecs);
  const hours = Math.floor(secs / 3600);
  const mins = Math.floor((secs % 3600) / 60);
  const remSecs = secs % 60;
  if (hours > 0) {
    return locale === "id" ? `${hours} jam ${mins} menit` : `${hours}h ${mins}m`;
  }
  return locale === "id"
    ? remSecs > 0 ? `${mins} menit ${remSecs} detik` : `${mins} menit`
    : remSecs > 0 ? `${mins}m ${remSecs}s` : `${mins}m`;
}
