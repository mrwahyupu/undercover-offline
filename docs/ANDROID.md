# Build APK Android (ARM64)

> **Status:** APK ARM64 berhasil dibangun otomatis oleh GitHub Actions
> (`.github/workflows/android.yml`) dan diterbitkan di halaman **Releases** repo
> (APK sudah dicek: hanya `lib/arm64-v8a`, tanpa `uses-permission`).
> APK belum diuji di perangkat fisik; gunakan checklist di bawah.

## Cara termudah: unduh dari GitHub Releases
Setiap push ke `main` menjalankan test lalu membangun `undercover-offline.apk`
(ditandatangani debug key, cukup untuk dipasang/diuji). Buka halaman Releases repo di HP,
unduh APK terbaru, lalu izinkan "Instal aplikasi tidak dikenal" untuk browser.

Catatan teknis workflow (cargo-quad-apk 0.1.4 dibuat untuk toolchain lama):
- `Cargo.lock` harus versi 3 dan dependensi tanpa edition 2024 (library cargo 0.62 di dalamnya).
  Karena itu dipakai `rusqlite 0.32` dan tidak memakai `uuid`/`chrono`.
- Hanya build-tools 30.0.3 yang terlihat (butuh `dx`), JDK 8 (butuh `rt.jar`).
- NDK r25 diberi pembungkus `aarch64-linux-android-{ar,readelf,ld}` oleh `.github/ndk-compat.sh`.

## Konfigurasi yang sudah disiapkan
- `Cargo.toml` → `[package.metadata.android]` untuk **cargo-quad-apk** (packager resmi Macroquad):
  - `package_name = "com.undercoverwoi.undercover"`, label “Undercover Woi”.
    **Segmen terakhir `package_name` harus sama dengan nama crate (`undercover`)**, karena
    cargo-quad-apk memakainya untuk `System.loadLibrary(...)`. Jika berbeda, aplikasi langsung
    tertutup saat dibuka (UnsatisfiedLinkError). Workflow CI memeriksa hal ini.
  - `build_targets = ["aarch64-linux-android"]`
  - orientasi `portrait`, `android:exported = "true"` (wajib API 31+)
  - ikon di `android_res/mipmap-*/ic_launcher.png`
  - **tidak ada `uses_permission`** → manifest tanpa `INTERNET` atau izin lain.
- Database: `/data/data/<package>/files/undercover.db` (folder privat aplikasi; nama paket dibaca dari
  `/proc/self/cmdline`). Jika gagal dibuka, game tetap jalan dengan SQLite di memori.
- SQLite dikompilasi dari source (`rusqlite` fitur `bundled`), jadi tidak bergantung pada SQLite sistem.
- Font dan katalog kata di-embed ke binary; tidak perlu folder `assets` di APK.

## Opsi A — Build native (disarankan)
Prasyarat: JDK 8, Android SDK (platform 33, **build-tools 30.0.3** saja), Android NDK r25b, Rust stable terbaru.
Jalankan juga `bash .github/ndk-compat.sh $NDK_HOME` sekali (lihat catatan teknis di atas).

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
