#!/usr/bin/env bash
set -euo pipefail

app_dir="${HOME}/.local/lib/melora"
bin_dir="${HOME}/.local/bin"
data_dir="${HOME}/.local/share/applications"
icon_dir="${HOME}/.local/share/icons/hicolor/256x256/apps"
source_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"

if [[ "${1:-}" == "--uninstall" ]]; then
  rm -rf -- "$app_dir"
  rm -f -- "$bin_dir/melora" "$data_dir/melora.desktop" "$icon_dir/melora.png"
  exit 0
fi

mkdir -p -- "$app_dir" "$bin_dir" "$data_dir" "$icon_dir"
install -m 0755 "$source_dir/melora" "$app_dir/melora"
install -m 0644 "$source_dir/melora.png" "$app_dir/melora.png"
install -m 0644 "$source_dir/LICENSE" "$app_dir/LICENSE"
install -m 0644 "$source_dir/THIRD_PARTY.md" "$app_dir/THIRD_PARTY.md"
printf 'Melora install\n' > "$app_dir/install.txt"
ln -sfn "$app_dir/melora" "$bin_dir/melora"
install -m 0644 "$app_dir/melora.png" "$icon_dir/melora.png"
cat > "$data_dir/melora.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Melora
Comment=Local music library and player
Exec="$app_dir/melora" %U
Icon=melora
Terminal=false
Categories=AudioVideo;Audio;Player;Music;
StartupWMClass=melora
EOF
printf 'Installed Melora for this user. Ensure %s is on PATH to launch with melora.\n' "$bin_dir"
