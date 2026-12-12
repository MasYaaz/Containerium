# Peta Fitur Containerium

Dokumen ini merangkum fitur yang tersedia pada aplikasi desktop Containerium saat ini. Isinya mengikuti implementasi GPUI di `crates/containerium-gpui`, model dan preferensi di `crates/containerium-core`, serta adapter Docker/Podman di `crates/containerium-engine`.

## Ringkasan

Containerium adalah antarmuka desktop untuk mengelola engine Docker dan Podman melalui Docker-compatible API. Aplikasi mendeteksi jenis engine setelah koneksi dibuat, lalu menampilkan operasi yang didukung engine tersebut. Data resource dimuat saat koneksi berhasil dan diperbarui otomatis setiap lima detik; tombol Refresh juga tersedia.

## Navigasi utama

| Halaman | Fitur |
| --- | --- |
| **Container** | Daftar container, pencarian, pengurutan, filter status, mode grid/list, tindakan lifecycle, pembuatan dan pruning. Container infra Podman disembunyikan dari daftar biasa. |
| **Pods** | Daftar, pengurutan, pembuatan, pruning, dan tindakan lifecycle pod. Halaman ini hanya tersedia pada Podman. |
| **Image** | Daftar image, pull, build, hapus, pruning, dan membuka detail image. |
| **Search Images** | Mencari image pada Docker Hub atau registry yang diatur di Settings, lalu memulai pull dari hasil. |
| **Volume** | Daftar, pengurutan, pembuatan, hapus, pruning, dan inspeksi volume. |
| **Actions** | Memantau operasi latar seperti pull/build, melihat keluaran, menyalin output, dan membersihkan aksi yang sudah selesai. |
| **Engine Info** | Informasi koneksi dan ringkasan engine, host, sistem operasi, arsitektur, CPU, memori, dan penyimpanan bila disediakan engine. |
| **Settings** | Tema, registry pencarian image, serta preferensi umum yang statusnya dijelaskan di bagian Settings. |

Sidebar dapat diciutkan menjadi ikon. Lebar jendela minimum diterapkan agar kontrol utama tetap dapat digunakan.

## Koneksi

- Koneksi lokal yang ditemukan dapat dipilih dari halaman awal: Podman rootless (`$XDG_RUNTIME_DIR/podman/podman.sock`), Podman system (`/run/podman/podman.sock`), dan Docker (`/var/run/docker.sock`). Socket hanya ditawarkan bila berkasnya ditemukan.
- Koneksi lain dapat ditambahkan menggunakan nama dan URL API, lalu diedit, dipilih, atau dihapus dari daftar koneksi.
- Koneksi tersimpan di `${XDG_CONFIG_HOME:-~/.config}/pods/connections.json`. Koneksi terakhir digunakan dicatat di settings dan dicoba saat aplikasi dibuka kembali.
- Engine harus dapat dijangkau dan menyediakan API yang dikenali. Hak akses socket dan ketersediaan daemon tetap bergantung pada konfigurasi sistem.

## Container

### Daftar

- Mencari berdasarkan nama, image, atau ID; memfilter agar hanya container berjalan yang tampil; mengurutkan; dan mengutamakan container berjalan.
- Memilih tampilan grid atau list. Klik card/baris membuka detail.
- Card grid menampilkan ringkasan CPU, memori, dan lalu lintas jaringan ketika data statistik tersedia. Statistik detail dapat diperbarui dari halaman detail.
- Container infra Podman tidak ditampilkan sebagai container biasa.
- Membuat container dengan image dan opsi yang tersedia pada dialog; pull image, bila diminta, merupakan aksi tersendiri.
- Menjalankan, menghentikan, memulai ulang, pause/resume, menghapus, dan prune container yang tidak berjalan.

### Detail container

- **Overview**: ID, nama, waktu dibuat, status, image, health check, restart policy, port, pod, ukuran, waktu berjalan, dan mount/volume bila informasinya tersedia.
- Saat berjalan, bagian resource menampilkan CPU, penggunaan/batas memori, network, disk I/O, serta daftar proses yang disediakan engine. Ada aksi Refresh Stats.
- Tindakan tambahan: rename, commit menjadi image, copy file masuk/keluar, menjalankan health check manual bila didukung, dan membuat Kubernetes YAML bila didukung.
- **Logs**: melihat stream log, mencari teks dalam log, dan mengubah tampilan timestamp pada panel log.
- **Terminal**: terminal interaktif ke container berjalan.
- **Inspect**: data inspect dalam JSON terstruktur.

Terminal hanya ditawarkan untuk container berjalan. Health check manual memerlukan konfigurasi health check pada container; container tanpa konfigurasi akan menghasilkan pesan yang menjelaskan kondisi tersebut.

## Pods

- Hanya tersedia pada Podman; Docker tidak menyediakan resource pod melalui integrasi ini.
- Membuat pod dengan nama dan hostname opsional; menampilkan daftar serta membuka overview/inspect.
- Menjalankan, menghentikan, memulai ulang, pause/resume, menghapus, dan prune pod yang tidak berjalan.
- Pembuatan Kubernetes YAML tersedia bila didukung engine.

## Images

- Menampilkan image lokal dan mengurutkan berdasarkan atribut yang tersedia.
- **Pull** menerima referensi image registry, misalnya `docker.io/library/alpine:latest`.
- **Build** menggunakan direktori build context, Dockerfile, dan tag image.
- Detail image menyediakan **Overview**, **Inspect**, dan **History** (riwayat layer bila API mengembalikannya).
- Operasi image meliputi tag, untag, push, hapus, serta prune image yang tidak digunakan. Proses pull/build/push yang berjalan ditampilkan di Actions.

### Search Images

- Mengirim kata kunci ke pencarian image engine. Hasil menampilkan nama, registry, deskripsi, jumlah stars, dan penanda official bila tersedia.
- Hasil dapat langsung dipull. Registry yang disertakan pada referensi pull dibentuk dari registry hasil pencarian.
- Pada Docker, pencarian menggunakan Docker Hub. Pada Podman, pencarian dilakukan pada daftar registry yang dikonfigurasi.
- Registry tambahan bukan berarti Containerium mengindeks semua registry secara umum; dukungan pencarian dan format hasil bergantung pada API engine/registry.

## Volumes

- Membuat volume dengan nama opsional, menampilkan daftar dan metadata, menghapus, serta prune sesuai kemampuan engine.
- Detail volume menyediakan overview dan JSON inspect; metadata seperti driver dan mountpoint ditampilkan jika tersedia.
- Penghapusan/pruning dapat ditolak engine jika volume masih digunakan.

## Actions dan notifikasi

- Operasi panjang seperti pull, build, dan push berjalan di latar belakang. Pencarian image juga asinkron, tetapi tidak dicatat sebagai entri Actions.
- Actions mencatat status ongoing, selesai, gagal, atau dibatalkan beserta keluaran teksnya. Output dapat disalin; daftar aksi selesai dapat dibersihkan.
- Keberhasilan tindakan yang mengubah resource memicu pemuatan ulang data terkait. Error operasi ditampilkan sebagai notifikasi.

## Settings dan persistensi

Preferensi aplikasi tersimpan di `${XDG_CONFIG_HOME:-~/.config}/pods/settings.json`.

| Pengaturan | Status saat ini |
| --- | --- |
| **Appearance: System / Light / Dark** | Berfungsi. System mengikuti tema sistem; pilihan tersimpan. |
| **Image search registries** | Berfungsi untuk pencarian Podman. Nilai awal: `docker.io`, `quay.io`, `registry.fedoraproject.org`. Pisahkan beberapa host dengan koma. Pencarian Docker tetap menggunakan Docker Hub. |
| **Preferensi panel** | Pilihan urutan, arah urutan, tampilan grid/list, dan prioritas container berjalan disimpan. |
| **Prune all images** | Kontrol saat ini tersimpan, tetapi belum diterapkan pada operasi prune. Aksi prune image saat ini menjalankan pruning image yang tidak digunakan menurut implementasi engine. |
| **Prune external images** | Kontrol saat ini tersimpan, tetapi belum diterapkan pada permintaan prune. Kemampuan API Podman tersedia, namun opsi UI belum mengaktifkannya. |
| **Show timestamps in logs** | Preferensi global tersimpan, tetapi belum mengendalikan panel log. Panel Logs memiliki toggle timestamp lokalnya sendiri. |
| **Regular expressions, case-sensitive, whole words** | Opsi tersimpan di Settings, tetapi belum memengaruhi pencarian daftar resource maupun pencarian log saat ini. |

Catatan status di atas membedakan kontrol yang sudah memiliki efek dari kontrol yang baru tampil/tersimpan, sehingga perilaku aplikasi tidak disalahartikan.

## Perbedaan Docker dan Podman

| Kapabilitas | Docker | Podman |
| --- | --- | --- |
| Container, image, volume | Ya | Ya |
| Pod | Tidak | Ya |
| Generate Kubernetes YAML | Tidak | Ya |
| Health check manual dari detail | Tidak | Ya, jika container memiliki health check |
| Pencarian image | Docker Hub | Registry yang dikonfigurasi |
| Prune external images | Tidak | Didukung API, tetapi opsi Settings UI saat ini belum diterapkan |
| Format image OCI/Docker dan opsi push TLS | Bergantung API | Kapabilitas tambahan tersedia melalui adapter |

Operasi yang tersedia juga dapat berubah menurut versi API dan konfigurasi daemon. Pesan dari engine menjadi sumber akhir bila suatu operasi tidak didukung atau resource sedang digunakan.

## Batasan yang diketahui

- Sejumlah preferensi umum pada Settings belum dihubungkan ke perilaku pencarian/log/pruning; rinciannya ada pada tabel Settings.
- Pencarian registry memerlukan dukungan search API dari engine; untuk Docker, hasil berasal dari Docker Hub.
- Daftar informasi dan statistik bergantung pada data yang dikembalikan engine. Nilai network atau proses bisa kosong/menunggu data.
- Fitur Pods (pod) hanya tersedia pada Podman dan tidak ditampilkan saat memakai Docker.
