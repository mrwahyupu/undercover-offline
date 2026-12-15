# Build APK Android (ARM64)

> **Status:** kode sudah lolos `cargo clippy --target aarch64-linux-android -- -D warnings`.
> APK **belum** pernah dibangun dan diuji di perangkat, karena lingkungan pengembangan
> yang dipakai tidak bisa mengunduh Android SDK/NDK. Ikuti langkah di bawah di komputer
> yang memiliki SDK/NDK, lalu uji di perangkat sebelum dirilis.

## Konfigurasi yang sudah disiapkan
- `Cargo.toml` → `[package.metadata.android]` untuk **cargo-quad-apk** (packager resmi Macroquad):
  - `package_name = "com.undercoveroffline.game"`, label “Undercover Offline”
  - `build_targets = ["aarch64-linux-android"]`
  - orientasi `portrait`, `android:exported = "true"` (wajib API 31+)
  - ikon di `android_res/mipmap-*/ic_launcher.png`
  - **tidak ada `uses_permission`** → manifest tanpa `INTERNET` atau izin lain.
- Database: `/data/data/<package>/files/undercover.db` (folder privat aplikasi; nama paket dibaca dari
  `/proc/self/cmdline`). Jika gagal dibuka, game tetap jalan dengan SQLite di memori.
- SQLite dikompilasi dari source (`rusqlite` fitur `bundled`), jadi tidak bergantung pada SQLite sistem.
- Font dan katalog kata di-embed ke binary; tidak perlu folder `assets` di APK.

## Opsi A — Build native (disarankan)
Prasyarat: JDK 17, Android SDK (platform 33/34, build-tools), Android NDK r25b–r27, Rust stable terbaru.

```bash
rustup target add aarch64-linux-android
cargo install cargo-quad-apk

export ANDROID_HOME=$HOME/Android/Sdk
export NDK_HOME=$ANDROID_HOME/ndk/<versi-ndk>

cargo quad-apk build --release
# hasil: target/android-artifacts/release/apk/undercover.apk
```

Jika build `libsqlite3-sys` gagal menemukan compiler C, arahkan ke clang NDK:
```bash
TOOLCHAIN=$NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin
export CC_aarch64_linux_android=$TOOLCHAIN/aarch64-linux-android26-clang
export AR_aarch64_linux_android=$TOOLCHAIN/llvm-ar
```
(Windows: `windows-x86_64`, macOS: `darwin-x86_64`.)

## Opsi B — Docker
```bash
docker run --rm -v "$(pwd)":/root/src -w /root/src notfl3/cargo-apk \
  bash -c "rustup update stable && rustup default stable && rustup target add aarch64-linux-android && cargo quad-apk build --release"
```
Image `notfl3/cargo-apk` membawa Rust lama; `rustup update` diperlukan karena proyek butuh Rust stable terbaru.

## Tanda tangan rilis
```bash
keytool -genkey -v -keystore undercover.keystore -alias undercover -keyalg RSA -validity 10000
cargo quad-apk build --release --nosign
apksigner sign --ks undercover.keystore --ks-key-alias undercover \
  target/android-artifacts/release/apk/undercover.apk
apksigner verify target/android-artifacts/release/apk/undercover.apk
```
(Build tanpa `--nosign` memakai debug key — cukup untuk uji coba.)

## Verifikasi offline & instalasi
```bash
aapt dump permissions target/android-artifacts/release/apk/undercover.apk   # harus kosong
adb install -r target/android-artifacts/release/apk/undercover.apk
adb logcat | grep -i -E "undercover|SAPP|RustStdoutStderr"
```

## Checklist uji di perangkat
- [ ] Aplikasi terbuka portrait, teks terbaca, tombol bisa diketuk, list bisa digeser.
- [ ] Keyboard muncul saat mengetuk kolom nama/tebakan dan huruf masuk.
- [ ] Main satu permainan penuh (reveal, Doctor, Detective, voting, revote, Mr. White, hasil).
- [ ] Tutup aplikasi di tengah permainan → buka lagi → “Lanjutkan Permainan” muncul.
- [ ] Statistik & riwayat tetap ada setelah aplikasi ditutup.
- [ ] Mode pesawat aktif: semua fitur tetap berjalan.

Catatan: tombol Back Android menutup activity (perilaku bawaan miniquad 0.4). Karena setiap aksi
langsung disimpan, permainan bisa dilanjutkan dari menu utama.
