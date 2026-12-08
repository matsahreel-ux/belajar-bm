#!/usr/bin/env bash
# Pasang Belajar Bahasa Melayu di Linux (Manjaro/Arch dll) dari pakej siap bina.
# Tiada Rust diperlukan. Jalankan dalam folder yang sama dengan fail 'belajar_bm':
#   bash pasang-binari.sh
set -e
cd "$(dirname "$0")"

BIN="$HOME/.local/bin"
DATA="$HOME/.local/share/belajar_bm"   # kemajuan (kemajuan.txt) disimpan di sini
APPS="$HOME/.local/share/applications"
mkdir -p "$BIN" "$DATA" "$DATA/gambar" "$APPS"

install -m755 belajar_bm "$BIN/belajar_bm"

cat > "$APPS/belajar-bm.desktop" <<EOT
[Desktop Entry]
Type=Application
Name=Belajar Bahasa Melayu
Comment=Permainan pendidikan Bahasa Melayu untuk murid pemulihan
Exec=$BIN/belajar_bm
Path=$DATA
Terminal=false
Icon=applications-education
Categories=Education;Game;
EOT

command -v update-desktop-database >/dev/null && update-desktop-database "$APPS" || true

echo
echo "Siap! Cari 'Belajar Bahasa Melayu' dalam menu aplikasi."
