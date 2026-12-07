# Kuras

Aplikasi desktop cross-platform (macOS & Windows) untuk menganalisis dan membersihkan ruang disk secara aman, cepat, dan transparan bagi pengguna umum maupun developer.

Dikembangkan oleh **Fanja** ([fanja.web.id](https://fanja.web.id)).

## Tampilan Aplikasi

![Kuras Overview](docs/screenshot-overview.png)

## Panduan Download

Unduh installer sesuai perangkat Anda di halaman [GitHub Releases](https://github.com/Fanjaa/kuras/releases):

| Sistem Operasi | Arsitektur | File yang Diunduh |
|---|---|---|
| **macOS** | Semua Mac (Apple Silicon M1–M4 & Intel) | `Kuras_<versi>_universal.dmg` |
| **Windows** | 64-bit Intel / AMD (paling umum) | `Kuras_<versi>_x64-setup.exe` (atau `.msi`) |
| **Windows** | ARM64 (Snapdragon / Surface ARM) | `Kuras_<versi>_arm64-setup.exe` |

> Jika tidak yakin menggunakan Windows versi apa, sebagian besar laptop/PC Windows memakai **64-bit (`x64`)**.

> **Status Platform:** Kuras saat ini **optimal dan telah diuji penuh di macOS** (Apple Silicon & Intel). Build Windows tersedia sebagai rilis awal (`.exe` / `.msi` untuk `x64` & `ARM64`) untuk pembersihan cache browser, `%TEMP%`, cache Windows Update, package manager, Docker, dan proyek developer — pengosongan Recycle Bin di Windows masih dilakukan lewat Recycle Bin bawaan Windows.

## Prinsip Keamanan
- **Zero Auto-Delete:** Kuras tidak pernah menghapus file secara otomatis atau di background. Alur wajib: **Scan → Analisis → Pilih Manual → Preview (Dry Run) → Konfirmasi**.
- **Move to Trash Default:** Penghapusan menggunakan Trash/Recycle Bin secara default (Permanent Delete membutuhkan opt-in eksplisit + konfirmasi kedua).
- **Hardcoded Safety Blocklist:** Path sensitif (`.ssh`, `.gnupg`, `.env`, Keychain, Docker Local Volumes, active containers, database lokal, profile/cookie/password browser, dan file inti OS) selalu dilindungi di level Rust.
- **Ringan & Zero Self-Bloat:** Hasil scan hanya hidup di memori, audit log dibatasi maksimal 100 entri (`< 500 KB`), dan tanpa background daemon.

## Arsitektur Workspace
- `crates/kuras-core` — Domain model, safety blocklist, rule-based project detector, OS providers (`MacOsProvider`, `WindowsProvider`), dan recommendation engine.
- `crates/kuras-scanner` — Parallel disk & artifact scanner (`jwalk` + `rayon`) dengan bounded thread pool dan instant cancel.
- `crates/kuras-cleaner` — Eksekutor pembersihan aman (`dry_run`, Move to Trash, permanent delete opsional, capped audit log).
- `crates/kuras-cli` — Binary CLI (`kuras scan`, `kuras explain`, `kuras clean --dry-run`).
- `src-tauri` — Backend Tauri v2 (IPC commands & streaming progress events).
- `src` — Frontend Vue 3 + TypeScript + Tailwind CSS.

## Pengembangan & Testing

```sh
# Jalankan aplikasi desktop (dev mode)
pnpm tauri dev

# Jalankan seluruh unit test Rust
cargo test --workspace --exclude kuras

# Jalankan CLI
cargo run -p kuras-cli -- scan
cargo run -p kuras-cli -- explain
cargo run -p kuras-cli -- clean --dry-run

# Build production (.app / .dmg)
pnpm tauri build
```

## Catatan Instalasi macOS (Jika Muncul Peringatan Keamanan)
Karena aplikasi ini belum menggunakan sertifikat berbayar Apple Developer ID, macOS dapat menampilkan peringatan *"Apple could not verify Kuras"* saat pertama kali dibuka.

**Cara paling mudah (tanpa Terminal):**
1. Buka file `.dmg` dan seret ikon **Kuras** ke folder **Applications**.
2. Coba buka **Kuras** seperti biasa — jika muncul peringatan keamanan, klik **Done / OK**.
3. Buka **System Settings** (Pengaturan Sistem) → **Privacy & Security** → gulir ke bawah, lalu klik **Open Anyway** (Tetap Buka).

**Opsi cepat via Terminal (opsional):**
Tekan `Cmd + Space`, ketik **Terminal** lalu tekan Enter, kemudian tempel dan jalankan perintah berikut sekali saja:

```sh
xattr -cr /Applications/Kuras.app
```
