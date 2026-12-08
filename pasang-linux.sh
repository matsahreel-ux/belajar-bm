#!/usr/bin/env bash
# Bina dan pasang Belajar Bahasa Melayu di Linux (Manjaro/Arch).
# Jalankan dalam folder belajar_bm:  bash pasang-linux.sh
set -e

# Pasang Rust jika belum ada
command -v cargo >/dev/null || sudo pacman -S --needed --noconfirm rust

cargo build --release

BIN="$HOME/.local/bin"
DATA="$HOME/.local/share/belajar_bm"   # kemajuan (kemajuan.txt) disimpan di sini
APPS="$HOME/.local/share/applications"
mkdir -p "$BIN" "$DATA" "$DATA/gambar" "$APPS"

install -m755 target/release/belajar_bm "$BIN/belajar_bm"

cat > "$APPS/belajar-bm.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Belajar Bahasa Melayu
Comment=Permainan pendidikan Bahasa Melayu untuk murid pemulihan
Exec=$BIN/belajar_bm
Path=$DATA
Terminal=false
Icon=applications-education
Categories=Education;Game;
EOF

command -v update-desktop-database >/dev/null && update-desktop-database "$APPS" || true

echo
echo "Siap! Cari 'Belajar Bahasa Melayu' dalam menu aplikasi."
echo "Atau dalam terminal:  cd $DATA && $BIN/belajar_bm"
