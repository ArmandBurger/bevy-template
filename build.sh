#!/usr/bin/env bash
set -euo pipefail

# ── State ──────────────────────────────────────────────────────────
RUST_BUILD_TYPE=0     # 0=Debug, 1=Release (controls cargo --release for .so files)
APK_BUILD_TYPE=0      # 0=Debug, 1=Release (controls gradle assembleDebug/Release)
FEATURE_TIER=1        # 0=Default(production), 1=testing, 2=dev
DYNAMIC_LINKING=0     # bevy/dynamic_linking — orthogonal to tier
ARCH_ARM64=1
ARCH_ARMV7=0
ARCH_X86=0
ARCH_X86_64=0
BUILD_TARGET=3        # 0=Rust lib, 1=cargo-ndk, 2=Gradle, 3=Gradle+Install
CURSOR=0
MAX_ITEM=16

# dev umbrella minus dynamic_linking — used when Dev tier is selected without dynamic linking.
# Mirror of root `Cargo.toml`'s `dev` feature minus `dynamic_linking` exactly:
# `testing` transitively pulls in `ads_rewarded` (→ `ads` foundation) and the
# 5 V1 puzzle modes (including `takuzu`); `ads_interstitial` and `ads_testing`
# must be explicit since they live in `dev` only. `achievements` and
# `benchmarks` are commented out of the root `dev` umbrella so they stay out
# here too — keeps the desktop `--features dev` build byte-equivalent to the
# Android `--features $DEV_NO_DYNLINK` build.
DEV_NO_DYNLINK="testing,killer,calcudoku,skyscrapers,hitori,nonogram,hidato,kakuro,daily,ads_interstitial,ads_testing"

# ── Colors ─────────────────────────────────────────────────────────
BOLD='\033[1m'
DIM='\033[2m'
CYAN='\033[36m'
GREEN='\033[32m'
YELLOW='\033[33m'
RED='\033[31m'
INV='\033[7m'
NC='\033[0m'

# ── TUI helpers ────────────────────────────────────────────────────
hide_cursor() { printf '\033[?25l'; }
show_cursor() { printf '\033[?25h'; }
cleanup() { show_cursor; printf '\033[0m'; stty sane 2>/dev/null; }
trap cleanup EXIT INT TERM

read_key() {
    local key
    IFS= read -rsn1 key
    if [[ "$key" == $'\x1b' ]]; then
        read -rsn2 -t 0.05 key 2>/dev/null || true
        case "$key" in
            '[A') echo "UP" ;;
            '[B') echo "DOWN" ;;
            *) ;;
        esac
    elif [[ "$key" == "" ]]; then
        echo "ENTER"
    elif [[ "$key" == " " ]]; then
        echo "SPACE"
    elif [[ "$key" == "q" || "$key" == "Q" ]]; then
        echo "QUIT"
    fi
}

radio() { [[ $1 -eq $2 ]] && printf "(${GREEN}o${NC})" || printf "( )"; }
check() { [[ $1 -eq 1 ]] && printf "[${GREEN}x${NC}]" || printf "[ ]"; }

row() {
    local idx=$1 label=$2 marker=$3
    if [[ $CURSOR -eq $idx ]]; then
        printf "  ${INV}${BOLD} %b %s ${NC}\n" "$marker" "$label"
    else
        printf "   %b %s\n" "$marker" "$label"
    fi
}

# ── Render ─────────────────────────────────────────────────────────
render() {
    printf '\033[2J\033[H'
    echo ""
    printf "  ${BOLD}${CYAN}╔═══════════════════════════════════════════╗${NC}\n"
    printf "  ${BOLD}${CYAN}║         Build System                      ║${NC}\n"
    printf "  ${BOLD}${CYAN}╚═══════════════════════════════════════════╝${NC}\n"
    echo ""
    printf "  ${BOLD}Rust Build Type${NC} ${DIM}(.so / cargo profile)${NC}\n"
    row 0 "Debug"   "$(radio $RUST_BUILD_TYPE 0)"
    row 1 "Release" "$(radio $RUST_BUILD_TYPE 1)"
    echo ""
    printf "  ${BOLD}APK Build Type${NC} ${DIM}(gradle assemble task)${NC}\n"
    row 2 "Debug"   "$(radio $APK_BUILD_TYPE 0)"
    row 3 "Release" "$(radio $APK_BUILD_TYPE 1)"
    echo ""
    printf "  ${BOLD}Feature Tier${NC} ${DIM}(cargo features)${NC}\n"
    row 4 "Default (production)" "$(radio $FEATURE_TIER 0)"
    row 5 "Testing"              "$(radio $FEATURE_TIER 1)"
    row 6 "Dev"                  "$(radio $FEATURE_TIER 2)"
    echo ""
    printf "  ${BOLD}Dynamic Linking${NC} ${DIM}(bevy/dynamic_linking)${NC}\n"
    row 7 "Enabled" "$(check $DYNAMIC_LINKING)"
    echo ""
    printf "  ${BOLD}NDK Architectures${NC}\n"
    row 8  "arm64-v8a"   "$(check $ARCH_ARM64)"
    row 9  "armeabi-v7a" "$(check $ARCH_ARMV7)"
    row 10 "x86"         "$(check $ARCH_X86)"
    row 11 "x86_64"      "$(check $ARCH_X86_64)"
    echo ""
    printf "  ${BOLD}Build Target${NC}\n"
    row 12 "Rust lib (cargo build)"  "$(radio $BUILD_TARGET 0)"
    row 13 "cargo-ndk"               "$(radio $BUILD_TARGET 1)"
    row 14 "Full Gradle build"       "$(radio $BUILD_TARGET 2)"
    row 15 "Gradle + Install APK"    "$(radio $BUILD_TARGET 3)"
    row 16 "AAB Bundle Release"      "$(radio $BUILD_TARGET 4)"
    echo ""
    printf "  ${DIM}↑↓ navigate  ␣ toggle  ↵ build  q quit${NC}\n"
}

# ── Toggle ─────────────────────────────────────────────────────────
toggle() {
    case $CURSOR in
        0)  RUST_BUILD_TYPE=0 ;;
        1)  RUST_BUILD_TYPE=1 ;;
        2)  APK_BUILD_TYPE=0 ;;
        3)  APK_BUILD_TYPE=1 ;;
        4)  FEATURE_TIER=0 ;;
        5)  FEATURE_TIER=1 ;;
        6)  FEATURE_TIER=2 ;;
        7)  DYNAMIC_LINKING=$(( 1 - DYNAMIC_LINKING )) ;;
        8)  ARCH_ARM64=$(( 1 - ARCH_ARM64 )) ;;
        9)  ARCH_ARMV7=$(( 1 - ARCH_ARMV7 )) ;;
        10) ARCH_X86=$(( 1 - ARCH_X86 )) ;;
        11) ARCH_X86_64=$(( 1 - ARCH_X86_64 )) ;;
        12) BUILD_TARGET=0 ;;
        13) BUILD_TARGET=1 ;;
        14) BUILD_TARGET=2 ;;
        15) BUILD_TARGET=3 ;;
        16) BUILD_TARGET=4 ;;
    esac
}

# ── Build ──────────────────────────────────────────────────────────
do_build() {
    show_cursor
    printf '\033[2J\033[H'

    local profile_flag=""
    local features_arg=""
    local gradle_task="assembleDebug"
    [[ $RUST_BUILD_TYPE -eq 1 ]] && profile_flag="--release"
    [[ $APK_BUILD_TYPE -eq 1 ]] && gradle_task="assembleRelease"

    case $FEATURE_TIER in
        0)
            [[ $DYNAMIC_LINKING -eq 1 ]] && features_arg="--features dynamic_linking"
            ;;
        1)
            if [[ $DYNAMIC_LINKING -eq 1 ]]; then
                features_arg="--no-default-features --features testing,dynamic_linking"
            else
                features_arg="--no-default-features --features testing"
            fi
            ;;
        2)
            if [[ $DYNAMIC_LINKING -eq 1 ]]; then
                features_arg="--no-default-features --features dev"
            else
                features_arg="--no-default-features --features $DEV_NO_DYNLINK"
            fi
            ;;
    esac

    # Collect archs
    local archs=()
    [[ $ARCH_ARM64 -eq 1 ]]  && archs+=("arm64-v8a")
    [[ $ARCH_ARMV7 -eq 1 ]]  && archs+=("armeabi-v7a")
    [[ $ARCH_X86 -eq 1 ]]    && archs+=("x86")
    [[ $ARCH_X86_64 -eq 1 ]] && archs+=("x86_64")

    if [[ $BUILD_TARGET -ge 1 && ${#archs[@]} -eq 0 ]]; then
        printf "${RED}Error: No architectures selected for NDK build.${NC}\n"
        echo "Press any key to return..."
        read -rsn1
        hide_cursor
        return
    fi

    local ok=true

    case $BUILD_TARGET in
        0)
            echo ">>> cargo build $profile_flag $features_arg"
            cargo build $profile_flag $features_arg || ok=false
            ;;
        1)
            local target_args=""
            for a in "${archs[@]}"; do target_args+=" -t $a"; done
            echo ">>> cargo ndk$target_args -o platform/android/app/src/main/jniLibs build $profile_flag $features_arg"
            cargo ndk $target_args -o platform/android/app/src/main/jniLibs build $profile_flag $features_arg || ok=false
            ;;
        2|3)
            local target_args=""
            for a in "${archs[@]}"; do target_args+=" -t $a"; done
            echo ">>> cargo ndk$target_args -o platform/android/app/src/main/jniLibs build $profile_flag $features_arg"
            if cargo ndk $target_args -o platform/android/app/src/main/jniLibs build $profile_flag $features_arg; then
                echo ""
                echo ">>> cd platform/android && ./gradlew $gradle_task"
                (cd platform/android && ./gradlew "$gradle_task") || ok=false

                if [[ $BUILD_TARGET -eq 3 && "$ok" == true ]]; then
                    echo ""
                    # Find the APK
                    local apk_dir="platform/android/app/build/outputs/apk"
                    local apk_path=""
                    if [[ $APK_BUILD_TYPE -eq 1 ]]; then
                        if [[ -f "$apk_dir/release/app-release.apk" ]]; then
                            apk_path="$apk_dir/release/app-release.apk"
                        else
                            apk_path="$apk_dir/release/app-release-unsigned.apk"
                        fi
                    else
                        apk_path="$apk_dir/debug/app-debug.apk"
                    fi

                    if ! [[ -f "$apk_path" ]]; then
                        printf "${YELLOW}APK not found at expected path: $apk_path${NC}\n"
                    elif adb devices 2>/dev/null | grep -q 'device$'; then
                        echo ">>> adb install -r $apk_path"
                        adb install -r "$apk_path" || printf "${RED}Install failed.${NC}\n"
                    else
                        printf "${YELLOW}No device connected, skipping install.${NC}\n"
                    fi
                fi
            else
                ok=false
            fi
            ;;
        4)
            local target_args=""
            for a in "${archs[@]}"; do target_args+=" -t $a"; done
            echo ">>> cargo ndk$target_args -o platform/android/app/src/main/jniLibs build $profile_flag $features_arg"
            if cargo ndk $target_args -o platform/android/app/src/main/jniLibs build $profile_flag $features_arg; then
                echo ""
                echo ">>> cd platform/android && ./gradlew bundleRelease"
                (cd platform/android && ./gradlew bundleRelease) || ok=false

                if [[ "$ok" == true ]]; then
                    local aab_path="platform/android/app/build/outputs/bundle/release/app-release.aab"
                    echo ""
                    if [[ -f "$aab_path" ]]; then
                        printf "${GREEN}AAB ready:${NC} %s\n" "$aab_path"
                        printf "Upload to Play Console → Internal testing track.\n"
                    else
                        printf "${YELLOW}AAB not found at expected path: $aab_path${NC}\n"
                    fi
                fi
            else
                ok=false
            fi
            ;;
    esac

    echo ""
    if [[ "$ok" == true ]]; then
        printf "${GREEN}Build complete.${NC}\n"
    else
        printf "${RED}Build failed.${NC}\n"
    fi
    echo "Press any key to return to menu..."
    read -rsn1
    hide_cursor
}

# ── Main ───────────────────────────────────────────────────────────
main() {
    hide_cursor
    while true; do
        render
        case "$(read_key)" in
            UP)    (( CURSOR > 0 )) && (( CURSOR-- )) || true ;;
            DOWN)  (( CURSOR < MAX_ITEM )) && (( CURSOR++ )) || true ;;
            SPACE) toggle ;;
            ENTER) do_build ;;
            QUIT)  break ;;
        esac
    done
}

main
