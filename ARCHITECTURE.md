# Containerium Architecture

Containerium adalah aplikasi desktop GPUI untuk mengelola Docker dan Podman melalui satu antarmuka Docker-compatible API. Workspace terdiri dari tiga crate dengan dependensi satu arah: `containerium-core` -> `containerium-engine` -> `containerium-ui`.

## Struktur Workspace

```text
containerium-ui  (bin, GPUI, gpui-component, ashpd Linux)
  |-- state/   (ClientEntity, ConnectionManagerEntity, store resource)
  |-- ui/      (components/, pages/<feature>/)
  |-- root.rs  (PodsApp: sidebar, tab aktif, detail panel)
  |
  +-- containerium-core  (domain, settings, i18n/gettext, rt/Promise)
  |
  +-- containerium-engine (Engine API, DTO, opts, archive, conn)
        +-- bollard (Docker) & podman-api (Podman)
```

### `crates/containerium-core`

Kontrak bersama tanpa UI: tipe domain (`domain/mod.rs`), `AppSettings` (`settings.rs`), runtime tokio bersama (`rt.rs`: `Promise`, `Pipe`), dan helper terjemahan (`i18n.rs`: `gettext`, `gettext_f`, `ngettext`). Crate ini **tidak boleh** bergantung pada `gpui`.

### `crates/containerium-engine`

Adapter headless untuk Docker (`bollard`) dan Podman (`podman-api`). Pintu masuk utamanya `Engine` (`lib.rs`) yang mendeteksi engine, mengekspos `Capabilities`, serta menghasilkan objek API (`containers()`, `images()`, `pods()`, `volumes()`, `events()`). Modul pendukung: `api/` (operasi per resource), `dto/` (model hasil yang seragam), `opts/` (opsi request), `conn.rs` (multiplexer exec/TTY), `auth.rs`, dan `archive.rs` (tar/zip). Crate ini **tidak boleh** bergantung pada `gpui`.

### `crates/containerium-ui`

Aplikasi GPUI: `root.rs` merakit dashboard, `state/` menyimpan `ClientEntity` (engine, store containers/images/pods/volumes, antrean aksi) dan `ConnectionManagerEntity`, sedangkan `ui/` berisi tampilan. `ui/pages/` dibagi per fitur (`containers`, `pods`, `images`, `volumes`, `welcome`, plus panel tunggal `settings`, `inspect`, `activity_log`, `engine_info`, `image_search`); dialog fitur berada di `pages/<feature>/dialogs/` (atau `pods/dialogs.rs`). Widget dan alur UI yang dipakai lintas halaman tinggal di `ui/components/`.

## Alur Data Utama

```mermaid
flowchart LR
    UI[render_*_panel / dialog] --> Client[ClientEntity]
    Client --> Engine[Engine]
    Engine --> Docker[bollard / Docker]
    Engine --> Podman[podman-api / Podman]
    Podman --> DTO[dto::*]
    Docker --> DTO
    DTO --> Store[state/*Store] --> Client
    Client --> UI
```

- `ClientEntity` menjalankan aksi lewat `run_action`/`run_resource_action` (task tokio + `Promise`) dan memperbarui store setelah `refresh()`.
- Aksi ke engine memakai `engine.containers().get(id)`, `engine.images()`, dst.; hasil dinormalisasi di `dto/`.
- `ui/pages/` membaca state lewat `Entity<ClientEntity>` dan mengirim klik ke method publik `ClientEntity`, bukan langsung ke `bollard`/`podman-api`.

## Peta Progressive Disclosure 3 Tier

### Tier 1 — Navigation & Graph

Baca `ARCHITECTURE.md` ini lalu `graphify-out/GRAPH_REPORT.md` sebelum menyentuh kode. Jalankan `graphify update .` setelah perubahan kode (tanpa biaya API) agar `graph.json`, `GRAPH_REPORT.md`, dan `graph.html` segar. `.graphifyignore` menyaring `target/`, `graphify-out/`, `.agents/`, locale JSON, `data/`, `packaging/`, `Cargo.lock`, dan metadata non-kode lain sehingga graph hanya berisi kode; jangan menambahkan file baru ke graph kecuali diminta. Untuk pertanyaan struktural gunakan `graphify query`, `def`, `callers`, `importers`, `tests`, `outline` daripada memindai seluruh repo. `AGENTS.md` dan `graphify-out/` sengaja di-gitignore; `ARCHITECTURE.md` ikut terlacak git.

### Tier 2 — Feature-Isolated UI (`crates/containerium-ui/src/ui/pages/<feature>/`)

- **Zero cross-feature imports.** Halaman dalam `pages/containers/`, `pages/images/`, `pages/pods/`, `pages/volumes/`, dan `pages/welcome/` tidak boleh meng-import modul fitur lain (mis. `containers` tidak meng-import `images`). Helper lintas halaman yang sah saat ini hanya di `pages/mod.rs` (`SelectedItem`, `format_bytes`, `short_id`, `container_summary`), `pages/inspect.rs`, dan `ui/components/`.
- **Komponen bersama ke `ui/components/`.** Tombol aksi, header detail, status badge, dialog konfirmasi (`open_confirm_dialog`), dan frame halaman dipakai ulang dari sana; jangan menduplikasinya per halaman.
- **Narrow interface.** Untuk komponen/dialog baru, hindari melempar seluruh `Entity<ClientEntity>` bila cukup satu handle atau callback. Bawa data yang dibutuhkan (id, nama, status) plus handle/callback spesifik; dialog fitur sebaiknya menerima `Entity<ClientEntity>` hanya jika benar-benar memanggil beberapa operasi state. Untuk tombol di dalam baris yang juga punya `on_click` navigasi, panggil `cx.stop_propagation()`.

### Tier 3 — Headless Core & Engine (`containerium-engine`, `containerium-core`)

- **Bebas GPUI dan tanpa dependensi balik.** `containerium-core` dan `containerium-engine` tidak boleh meng-import `gpui`, `gpui_component`, atau `containerium-ui`; `containerium-core` tidak bergantung pada crate workspace mana pun, dan `containerium-engine` hanya bergantung pada `containerium-core`.
- **Logika di headless, UI hanya merender.** Parsing, operasi arsip tar/zip (`archive.rs`: `pack_file`, `unpack_file`, `zip_from_tar`, `tar_from_zip`, `unzip_to_dir`, `pack_dir`), validasi path, script shell exec (`api/container.rs`), dan state machine (`ContainerStatus`, `PodStatus`, capability) wajib berada di crate headless.
- **Wajib unit test.** Setiap logika headless baru ditambah test di modulnya (lihat test yang ada di `archive.rs`, `parse_directory_listing` di `api/container.rs`, dan `i18n.rs`). Jalankan `cargo test -p containerium-engine` dan `cargo test -p containerium-core` saat mengubahnya.

## Konvensi Lintas Crate

- Teks UI memakai `gettext("...")` dan wajib punya key di `crates/containerium-core/locales/en.json` serta `id.json`.
- Error engine dioper sebagai `anyhow::Result`, lalu diterjemahkan ke notifikasi/`ClientEvent::Error` di UI.
- Ikon memakai `gpui_kit_assets::IconName` (di UI), bukan path gambar keras.
- Semua code path harus lolos `cargo check --workspace`; format memakai `cargo fmt --all` (`imports_granularity = "Item"`, `group_imports = "StdExternalCrate"`).
