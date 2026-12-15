#!/usr/bin/env bash
# cargo-quad-apk 0.1.4 mencari alat bergaya binutils (NDK <= r22):
#   <triple>-ar, <triple>-readelf, <triple>-ld, dan lib/gcc/<triple>/4.9.x.
# NDK r23+ hanya punya alat LLVM, jadi dibuat pembungkus yang setara.
set -euo pipefail
NDK="$1"
TRIPLE=aarch64-linux-android
API=26
TC="$NDK/toolchains/llvm/prebuilt/linux-x86_64"
SYSROOT="$TC/sysroot"
CLANG_LIB=$(dirname "$(find "$TC/lib64/clang" "$TC/lib/clang" -name 'libunwind.a' -path '*aarch64*' 2>/dev/null | head -1)")
echo "clang runtime: $CLANG_LIB"
test -n "$CLANG_LIB"

ln -sf "$TC/bin/llvm-ar" "$TC/bin/$TRIPLE-ar"
ln -sf "$TC/bin/llvm-readelf" "$TC/bin/$TRIPLE-readelf"

# Folder libgcc yang diharapkan: arahkan -lgcc ke builtins clang + libunwind.
GCC_DIR="$TC/lib/gcc/$TRIPLE/4.9.x"
mkdir -p "$GCC_DIR"
echo "INPUT(-lclang_rt.builtins-aarch64-android -lunwind)" > "$GCC_DIR/libgcc.a"

# Linker: ld.lld + objek CRT untuk shared library + runtime clang.
cat > "$TC/bin/$TRIPLE-ld" <<WRAP
#!/usr/bin/env bash
exec "$TC/bin/ld.lld" "$SYSROOT/usr/lib/$TRIPLE/$API/crtbegin_so.o" "\$@" \\
  -L "$CLANG_LIB" -L "$CLANG_LIB/.." -L "$SYSROOT/usr/lib/$TRIPLE/$API" -L "$SYSROOT/usr/lib/$TRIPLE" \\
  -lclang_rt.builtins-aarch64-android "$SYSROOT/usr/lib/$TRIPLE/$API/crtend_so.o"
WRAP
chmod +x "$TC/bin/$TRIPLE-ld"
ls -la "$TC/bin/$TRIPLE-"{ar,readelf,ld}
