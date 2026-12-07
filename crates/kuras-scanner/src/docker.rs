use kuras_core::format::{format_bytes, parse_size};
use kuras_core::os::{OsProvider, find_binary, run_command_full};
use kuras_core::{
    CategoryId, CommandAction, DockerContainerEntry, DockerImageEntry, DockerInfo, DockerUsageRow,
    DockerVolumeEntry, Item, Safety,
};
use std::collections::HashSet;
use std::path::PathBuf;
use std::time::Duration;

#[derive(serde::Deserialize)]
struct RawDockerDf {
    #[serde(rename = "Type")]
    kind: String,
    #[serde(rename = "TotalCount")]
    total_count: String,
    #[serde(rename = "Active")]
    active: String,
    #[serde(rename = "Size")]
    size: String,
    #[serde(rename = "Reclaimable")]
    reclaimable: String,
}

#[derive(serde::Deserialize)]
struct RawDockerImage {
    #[serde(rename = "ID")]
    id: String,
    #[serde(rename = "Repository")]
    repository: String,
    #[serde(rename = "Tag")]
    tag: String,
    #[serde(rename = "Size")]
    size: String,
    #[serde(rename = "CreatedSince")]
    created_since: String,
}

#[derive(serde::Deserialize)]
struct RawDockerContainer {
    #[serde(rename = "ID")]
    id: String,
    #[serde(rename = "Names")]
    names: String,
    #[serde(rename = "Image")]
    image: String,
    #[serde(rename = "Status")]
    status: String,
    #[serde(rename = "State")]
    state: String,
    #[serde(rename = "Size")]
    size: String,
}

#[derive(serde::Deserialize)]
struct RawDockerVolume {
    #[serde(rename = "Name")]
    name: String,
    #[serde(rename = "Driver")]
    driver: String,
}

fn parse_reclaimable(s: &str) -> u64 {
    let first = s.split_whitespace().next().unwrap_or("0B");
    parse_size(first).unwrap_or(0)
}

fn file_allocated_and_apparent(path: &std::path::Path) -> Option<(u64, u64)> {
    let meta = std::fs::metadata(path).ok()?;
    let apparent = meta.len();
    #[cfg(unix)]
    let allocated = {
        use std::os::unix::fs::MetadataExt;
        meta.blocks() * 512
    };
    #[cfg(not(unix))]
    let allocated = apparent;
    Some((allocated, apparent))
}

pub fn scan_docker(provider: &dyn OsProvider) -> (DockerInfo, Vec<Item>) {
    let mut info = DockerInfo::default();
    let extra = provider.extra_bin_dirs();

    for img in provider.docker_disk_images() {
        if img.exists()
            && let Some((alloc, app)) = file_allocated_and_apparent(&img)
        {
            info.disk_image_path = Some(img);
            info.disk_image_allocated = Some(alloc);
            info.disk_image_apparent = Some(app);
            break;
        }
    }

    let Some(bin) = find_binary("docker", &extra) else {
        info.message = Some("Docker CLI tidak ditemukan di sistem ini.".into());
        return (info, vec![]);
    };
    info.cli_found = true;

    let Ok(out) = run_command_full(&bin, &["system", "df", "--format", "{{json .}}"], Duration::from_secs(6)) else {
        info.message = Some("Docker CLI tidak merespons (timeout).".into());
        return (info, vec![]);
    };
    if !out.success {
        info.message = Some("Docker daemon sedang tidak berjalan. Jalankan Docker Desktop untuk memeriksa cache.".into());
        return (info, vec![]);
    }
    info.daemon_running = true;

    let mut rows = Vec::new();
    for line in out.stdout.lines().filter(|l| !l.trim().is_empty()) {
        let Ok(raw) = serde_json::from_str::<RawDockerDf>(line) else { continue };
        let protected = matches!(raw.kind.as_str(), "Local Volumes" | "Containers");
        rows.push(DockerUsageRow {
            kind: raw.kind,
            total_count: raw.total_count.trim().parse().unwrap_or(0),
            active: raw.active.trim().parse().unwrap_or(0),
            size_bytes: parse_size(&raw.size).unwrap_or(0),
            reclaimable_bytes: parse_reclaimable(&raw.reclaimable),
            protected,
        });
    }

    let anchor = info.disk_image_path.clone().unwrap_or_else(|| PathBuf::from("/var/run/docker.sock"));
    let mut items = Vec::new();

    // 1. Containers (stopped containers can be checked/removed; running containers are protected)
    let mut used_images: HashSet<String> = HashSet::new();
    if let Ok(ps_out) = run_command_full(&bin, &["ps", "-a", "--size", "--format", "{{json .}}"], Duration::from_secs(6))
        && ps_out.success
    {
        for line in ps_out.stdout.lines().filter(|l| !l.trim().is_empty()) {
            let Ok(raw) = serde_json::from_str::<RawDockerContainer>(line) else { continue };
            let running = raw.state.eq_ignore_ascii_case("running");
            used_images.insert(raw.image.clone());
            let size_bytes = parse_reclaimable(&raw.size);
            let item_id = if !running {
                let item = Item::new_command(
                    CategoryId::Docker,
                    format!("Container: {}", raw.names),
                    CommandAction::DockerRemoveContainer(raw.id.clone()),
                    anchor.clone(),
                    size_bytes,
                    Safety::ReviewRequired,
                    format!("Container berhenti ({}) dari image {}. Volume tetap aman.", raw.status, raw.image),
                );
                let id = item.id.clone();
                items.push(item);
                Some(id)
            } else {
                None
            };
            info.containers.push(DockerContainerEntry {
                id: raw.id,
                name: raw.names,
                image: raw.image,
                status: raw.status,
                running,
                size_bytes,
                item_id,
            });
        }
    }

    // 2. Images (all images listed; unused ones are selectable, in-use ones are protected)
    if let Ok(img_out) = run_command_full(&bin, &["images", "--format", "{{json .}}"], Duration::from_secs(6))
        && img_out.success
    {
        let mut seen_img: HashSet<String> = HashSet::new();
        for line in img_out.stdout.lines().filter(|l| !l.trim().is_empty()) {
            let Ok(raw) = serde_json::from_str::<RawDockerImage>(line) else { continue };
            let full_ref = if raw.tag == "<none>" || raw.tag.is_empty() {
                raw.repository.clone()
            } else {
                format!("{}:{}", raw.repository, raw.tag)
            };
            if !seen_img.insert(format!("{}:{}", raw.id, full_ref)) {
                continue;
            }
            let size_bytes = parse_size(&raw.size).unwrap_or(0);
            let in_use = used_images.contains(&full_ref) || used_images.contains(&raw.id);
            let is_dangling = raw.repository == "<none>" || raw.tag == "<none>";
            let item_id = if !in_use {
                let safety = if is_dangling { Safety::Safe } else { Safety::ReviewRequired };
                let reason = if is_dangling {
                    "Image dangling tanpa tag — aman dihapus."
                } else {
                    "Image tidak sedang dipakai container mana pun. Bisa di-pull ulang bila perlu."
                };
                let item = Item::new_command(
                    CategoryId::Docker,
                    format!("Image: {full_ref}"),
                    CommandAction::DockerRemoveImage(raw.id.clone()),
                    anchor.clone(),
                    size_bytes,
                    safety,
                    reason,
                );
                let id = item.id.clone();
                items.push(item);
                Some(id)
            } else {
                None
            };
            info.images.push(DockerImageEntry {
                id: raw.id,
                repository: raw.repository,
                tag: raw.tag,
                size_bytes,
                created_since: raw.created_since,
                in_use,
                item_id,
            });
        }
        info.images.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes));
    }

    // 3. Local Volumes (always protected, read-only list)
    if let Ok(vol_out) = run_command_full(&bin, &["volume", "ls", "--format", "{{json .}}"], Duration::from_secs(6))
        && vol_out.success
    {
        for line in vol_out.stdout.lines().filter(|l| !l.trim().is_empty()) {
            let Ok(raw) = serde_json::from_str::<RawDockerVolume>(line) else { continue };
            info.volumes.push(DockerVolumeEntry { name: raw.name, driver: raw.driver });
        }
    }

    // 4. Build Cache
    if let Some(bc) = rows.iter().find(|r| r.kind == "Build Cache")
        && bc.reclaimable_bytes > 0
    {
        items.push(Item::new_command(
            CategoryId::Docker,
            "Docker Build Cache",
            CommandAction::DockerBuilderPrune,
            anchor.clone(),
            bc.reclaimable_bytes,
            Safety::Safe,
            format!(
                "Build cache {} aman dibersihkan tanpa menyentuh database volume atau container.",
                format_bytes(bc.reclaimable_bytes)
            ),
        ));
    }

    if let Some(im) = rows.iter().find(|r| r.kind == "Images")
        && im.reclaimable_bytes > 0
    {
        items.push(Item::new_command(
            CategoryId::Docker,
            "Docker Unused Images (Prune All)",
            CommandAction::DockerImagePrune,
            anchor,
            im.reclaimable_bytes,
            Safety::Safe,
            format!(
                "Bersihkan semua image tak terpakai ({}) — container aktif & volume database tetap dilindungi.",
                format_bytes(im.reclaimable_bytes)
            ),
        ));
    }

    info.rows = rows;
    (info, items)
}
