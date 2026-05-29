#!/usr/bin/env bash
set -euo pipefail

# Generate Android launcher icon resources and the desktop window icon
# from two source SVGs.
#
#   - Framed source: a self-contained icon with baked-in padding and a
#     cream rounded background. Used for the legacy mipmap bitmaps that
#     pre-Android-8 launchers (and the adaptive icon legacy fallback)
#     render directly without any mask, and for the desktop window icon.
#   - Fullbleed source: edge-to-edge content with no background rect.
#     Used as the Android 8+ adaptive icon foreground, where the
#     launcher applies its own circle/squircle clip and draws the
#     adaptive background drawable behind the foreground.
#
# The script is idempotent: run it whenever either source SVG changes
# to refresh every density bucket and the desktop PNG.
#
# Usage:
#   scripts/generate-android-icons.sh [framed.svg] [fullbleed.svg]
# Defaults to assets/branding/launcher_framed.svg and
# assets/branding/launcher_fullbleed.svg.
#
# Requirements:
#   - inkscape (rasterization)
#   - ImageMagick `convert` (compositing the foreground onto a
#     transparent canvas at the adaptive icon safe zone)

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
FRAMED_SVG="${1:-$REPO_ROOT/assets/branding/launcher_framed.svg}"
FULLBLEED_SVG="${2:-$REPO_ROOT/assets/branding/launcher_fullbleed.svg}"
RES_DIR="$REPO_ROOT/assets/android-res"
DESKTOP_ICON="$REPO_ROOT/assets/icons/ic_launcher_64.png"

# Adaptive icon background colour. Matches the cream the framed SVG
# uses for its rounded backdrop so the adaptive icon's background
# drawable continues that colour behind the fullbleed foreground.
BG_COLOR='#f5f1e8'

BOLD='\033[1m'
DIM='\033[2m'
CYAN='\033[36m'
GREEN='\033[32m'
RED='\033[31m'
NC='\033[0m'

if [[ ! -f "$FRAMED_SVG" ]]; then
    printf "${RED}Error: framed source SVG not found:${NC} %s\n" "$FRAMED_SVG" >&2
    exit 1
fi

if [[ ! -f "$FULLBLEED_SVG" ]]; then
    printf "${RED}Error: fullbleed source SVG not found:${NC} %s\n" "$FULLBLEED_SVG" >&2
    exit 1
fi

if ! command -v inkscape >/dev/null 2>&1; then
    printf "${RED}Error: inkscape is required but not installed.${NC}\n" >&2
    exit 1
fi

if ! command -v convert >/dev/null 2>&1; then
    printf "${RED}Error: ImageMagick 'convert' is required but not installed.${NC}\n" >&2
    exit 1
fi

printf "${BOLD}${CYAN}Android icon generator${NC}\n"
printf "  framed    : %s\n" "$FRAMED_SVG"
printf "  fullbleed : %s\n" "$FULLBLEED_SVG"
printf "  output    : %s\n" "$RES_DIR"
echo ""

# Legacy launcher bitmap sizes per density bucket (48 dp × multiplier).
# These populate `mipmap-<density>/ic_launcher.png` and are used by
# pre-Android-8 launchers as well as the adaptive-icon legacy fallback.
DENSITIES=("mdpi" "hdpi" "xhdpi" "xxhdpi" "xxxhdpi")
LEGACY_SIZES=(48 72 96 144 192)

# Adaptive icon canvas sizes per density bucket (108 dp × multiplier).
# The full content must sit inside the 72 dp safe zone (≈ 66.6 % of
# the canvas) so launcher masks don't clip the important pixels.
ADAPTIVE_SIZES=(108 162 216 324 432)
SAFE_ZONE_RATIO="0.667"

printf "${BOLD}Legacy mipmap bitmaps${NC} ${DIM}(from framed source)${NC}\n"
for i in "${!DENSITIES[@]}"; do
    density="${DENSITIES[$i]}"
    size="${LEGACY_SIZES[$i]}"
    out_dir="$RES_DIR/mipmap-$density"
    mkdir -p "$out_dir"
    printf "  ${DIM}•${NC} mipmap-%-8s ${DIM}(%3dx%3d)${NC} ic_launcher.png\n" \
        "$density" "$size" "$size"
    inkscape "$FRAMED_SVG" -w "$size" -h "$size" \
        -o "$out_dir/ic_launcher.png" >/dev/null 2>&1
done
echo ""

printf "${BOLD}Adaptive icon foreground layers${NC} ${DIM}(from fullbleed source)${NC}\n"
for i in "${!DENSITIES[@]}"; do
    density="${DENSITIES[$i]}"
    canvas="${ADAPTIVE_SIZES[$i]}"
    content=$(awk -v canvas="$canvas" -v ratio="$SAFE_ZONE_RATIO" \
        'BEGIN { printf "%d", canvas * ratio }')
    offset=$(awk -v canvas="$canvas" -v content="$content" \
        'BEGIN { printf "%d", (canvas - content) / 2 }')
    out_dir="$RES_DIR/mipmap-$density"
    out_file="$out_dir/ic_launcher_foreground.png"
    printf "  ${DIM}•${NC} mipmap-%-8s ${DIM}(%3dx%3d canvas, %3dpx content)${NC} ic_launcher_foreground.png\n" \
        "$density" "$canvas" "$canvas" "$content"

    tmp_content=$(mktemp --suffix=.png)
    inkscape "$FULLBLEED_SVG" -w "$content" -h "$content" \
        -o "$tmp_content" >/dev/null 2>&1

    # Composite the rasterised content onto a transparent canvas of
    # the correct density size. The fullbleed source has no background
    # rect, so the surrounding canvas remains transparent and the
    # adaptive icon's background drawable shows through.
    convert -size "${canvas}x${canvas}" xc:transparent \
        "$tmp_content" -geometry "+${offset}+${offset}" -composite \
        "$out_file"

    rm -f "$tmp_content"
done
echo ""

printf "${BOLD}Desktop window icon${NC} ${DIM}(from framed source)${NC}\n"
printf "  ${DIM}•${NC} %s ${DIM}(64x64)${NC}\n" "${DESKTOP_ICON#$REPO_ROOT/}"
inkscape "$FRAMED_SVG" -w 64 -h 64 -o "$DESKTOP_ICON" >/dev/null 2>&1
echo ""

# Write the adaptive icon XML descriptors and the background colour
# resource. These are idempotent — overwriting them each run keeps
# the generated tree consistent with the script's contract.
printf "${BOLD}Adaptive icon descriptors + resources${NC}\n"

ANYDPI_DIR="$RES_DIR/mipmap-anydpi-v26"
mkdir -p "$ANYDPI_DIR"

cat > "$ANYDPI_DIR/ic_launcher.xml" <<'XML'
<?xml version="1.0" encoding="utf-8"?>
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
    <background android:drawable="@color/ic_launcher_background"/>
    <foreground android:drawable="@mipmap/ic_launcher_foreground"/>
    <monochrome android:drawable="@mipmap/ic_launcher_foreground"/>
</adaptive-icon>
XML
printf "  ${DIM}•${NC} mipmap-anydpi-v26/ic_launcher.xml\n"

cat > "$ANYDPI_DIR/ic_launcher_round.xml" <<'XML'
<?xml version="1.0" encoding="utf-8"?>
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
    <background android:drawable="@color/ic_launcher_background"/>
    <foreground android:drawable="@mipmap/ic_launcher_foreground"/>
    <monochrome android:drawable="@mipmap/ic_launcher_foreground"/>
</adaptive-icon>
XML
printf "  ${DIM}•${NC} mipmap-anydpi-v26/ic_launcher_round.xml\n"

VALUES_DIR="$RES_DIR/values"
mkdir -p "$VALUES_DIR"

cat > "$VALUES_DIR/ic_launcher_background.xml" <<XML
<?xml version="1.0" encoding="utf-8"?>
<resources>
    <color name="ic_launcher_background">${BG_COLOR}</color>
</resources>
XML
printf "  ${DIM}•${NC} values/ic_launcher_background.xml\n"

echo ""
printf "${GREEN}Done.${NC} Regenerated %d density buckets and the desktop icon.\n" \
    "${#DENSITIES[@]}"
