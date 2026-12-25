#!/bin/bash
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$here/../.." && pwd)"

usage() {
    echo "usage: TEAM=<team id> $0 <scenekit|tride|both> <cold|session|switch|look|soak|heat> [scene,scene,...]" >&2
    exit 2
}

[ $# -ge 2 ] || usage
case "$1" in
both) libs="scenekit tride" ;;
scenekit | tride) libs="$1" ;;
*) usage ;;
esac
scenario="$2"
case "$scenario" in
cold | session | switch | look | soak | heat) ;;
*) usage ;;
esac
scenes="${3:-busy,hardwork,zen}"
: "${TEAM:?set TEAM to the Apple development team id that signs the bench apps}"
bundle="${BUNDLE_ID:-dev.scenekit.bench}"
if [ "$scenario" = heat ]; then fps="${FPS:-30}"; else fps="${FPS:-60}"; fi
case "$scenario" in cold | session) runs="${RUNS:-5}" ;; heat) runs="${RUNS:-3}" ;; *) runs="${RUNS:-1}" ;; esac
rest="${REST_SECONDS:-600}"
heat_work="${HEAT_WORK_SECONDS:-888}"
finale="${FINALE_SECONDS:-10}"
scale="${PIXEL_SCALE:-2}"
build="${BUILD_DIR:-/tmp/scenekit-bench}"
out="${OUT:-$repo/.ignore/bench/$(date +%Y%m%d-%H%M%S)-$scenario-${fps}fps}"
trd_dir="${TRD_DIR:-$repo/reference/trd}"
tools="$repo/core/target/release"
converter="$repo/scenekit-tride-converter/target/release/scenekit-tride-converter"
filament_bin="$repo/scenekit-swift/build/filament/mac/filament/bin"
filament_version="$repo/scenekit-swift/build/filament/version"

device="${DEVICE:-$(xcrun devicectl list devices --json-output - 2>/dev/null | python3 -c '
import json, sys
devices = json.load(sys.stdin)["result"]["devices"]
for d in devices:
    hw, link = d.get("hardwareProperties", {}), d.get("connectionProperties", {})
    if hw.get("reality") == "physical" and hw.get("deviceType") == "iPhone" and link.get("tunnelState") == "connected":
        print(hw["udid"])
        break
')}"
if [ -z "$device" ]; then
    echo "no connected iPhone: connect one by cable or set DEVICE=<udid>" >&2
    xcrun devicectl list devices >&2
    exit 1
fi
mkdir -p "$out"

run_logged() {
    local log="$1"
    shift
    if ! "$@" >>"$log" 2>&1; then
        tail -20 "$log" >&2
        exit 1
    fi
}

build_scene() {
    local name="$1" trd="$trd_dir/$1.trd" work="$build/scenes/$1" log="$out/scene-$1.log"
    if cmp -s "$trd" "$work.trd" && cmp -s "$filament_version" "$work.filament" && [ -f "$work/packed/manifest.json" ]; then
        return
    fi
    echo "building our $name from $trd" >&2
    rm -rf "$work" "$work.trd" "$work.filament"
    mkdir -p "$work"
    unzip -q "$trd" -d "$work"
    rm -rf "$work/assets/materials"
    run_logged "$log" "$converter" "$work/manifest.json"
    run_logged "$log" "$tools/sk-matgen" "$work/manifest.json" "$work/materials" --compile desktop --matc "$filament_bin/matc"
    run_logged "$log" "$tools/sk-matgen" "$work/manifest.json" "$work/materials-ios" --compile ios --matc "$filament_bin/matc"
    run_logged "$log" "$tools/sk-pack" "$work" --basisu "$filament_bin/basisu"
    cp "$trd" "$work.trd"
    cp "$filament_version" "$work.filament"
}

target_of() {
    case "$1" in
    scenekit) echo SceneKitBench ;;
    tride) echo TrideBench ;;
    esac
}

prepare() {
    local lib="$1" dst name
    dst="$here/$(target_of "$lib")/Scenes"
    mkdir -p "$dst"
    for name in ${scenes//,/ }; do
        if [ ! -f "$trd_dir/$name.trd" ]; then
            echo "no $trd_dir/$name.trd (set TRD_DIR)" >&2
            exit 1
        fi
        if [ "$lib" = scenekit ]; then
            build_scene "$name"
            rsync -a --delete --exclude /manifest.json --exclude /assets/textures --exclude /assets/datablocks \
                --exclude '*.mat' --exclude '/materials*/*.params.json' "$build/scenes/$name/" "$dst/$name/"
        else
            rsync -a "$trd_dir/$name.trd" "$dst/$name.trd"
        fi
    done
}

build_app() {
    local lib="$1" target
    target="$(target_of "$lib")"
    prepare "$lib"
    (cd "$here/$target" && xcodegen generate --quiet)
    echo "building $target" >&2
    if ! xcodebuild -project "$here/$target/$target.xcodeproj" -scheme "$target" -configuration Release \
        -destination "id=$device" -derivedDataPath "$build/$target" \
        -allowProvisioningUpdates -allowProvisioningDeviceRegistration -skipPackagePluginValidation \
        DEVELOPMENT_TEAM="$TEAM" PRODUCT_BUNDLE_IDENTIFIER="$bundle" build >"$out/build-$lib.log" 2>&1; then
        grep -E 'error:' "$out/build-$lib.log" | tail -20 >&2
        exit 1
    fi
}

installed=""
use() {
    local target
    [ "$installed" = "$1" ] && return
    target="$(target_of "$1")"
    if [ "${CLEAN:-0}" = 1 ]; then
        xcrun devicectl device uninstall app -d "$device" "$bundle" >/dev/null 2>&1 || true
    fi
    echo "installing $target as $bundle" >&2
    local try
    for try in 1 2 3; do
        xcrun devicectl device install app -d "$device" \
            "$build/$target/Build/Products/Release-iphoneos/$target.app" >>"$out/install.log" 2>&1 && break
        [ "$try" = 3 ] && tail -20 "$out/install.log" >&2 && exit 1
        echo "install failed, retry $try" >&2
        sleep 10
    done
    installed="$1"
}

launch() {
    local lib="$1" scene_list="$2" run="$3" env line shot
    env=$(printf '{"BENCH_SCENARIO":"%s","BENCH_SCENES":"%s","BENCH_FPS":"%s","BENCH_RUN":"%s","BENCH_WORK_SECONDS":"%s","BENCH_STILL_SECONDS":"%s","BENCH_SOAK_MINUTES":"%s","BENCH_REST_SECONDS":"%s","BENCH_HEAT_WORK_SECONDS":"%s","BENCH_FINALE_SECONDS":"%s","BENCH_PIXEL_SCALE":"%s","SCENEKIT_MOTION":"%s"}' \
        "$scenario" "$scene_list" "$fps" "$run" "${WORK_SECONDS:-60}" "${STILL_SECONDS:-6}" "${SOAK_MINUTES:-20}" \
        "$rest" "$heat_work" "$finale" "$([ "$scenario" = heat ] && echo "$scale")" "${MOTION:-}")
    echo "running $lib $scenario $scene_list run $run" >&2
    xcrun devicectl device process launch --terminate-existing --console -d "$device" -e "$env" "$bundle" 2>&1 |
        while IFS= read -r line; do
            line="${line%$'\r'}"
            printf '%s\n' "$line" >>"$out/$lib-$scenario.log"
            case "$line" in
            '{'*) printf '%s\n' "$line" >>"$out/$lib-$scenario.jsonl" ;;
            *) continue ;;
            esac
            case "$line" in
            *'"kind":"still"'*)
                shot=$(python3 -c 'import json, sys; print(json.loads(sys.argv[1])["shot"])' "$line")
                xcrun devicectl device capture screenshot -d "$device" --destination "$out/$lib-$shot.png" -q ||
                    echo "screenshot $shot failed" >&2
                ;;
            *'"kind":"error"'* | *'"kind":"window"'* | *'"kind":"load"'* | *'"kind":"heat-scene"'*) echo "$line" >&2 ;;
            esac
        done || echo "launch $lib $scene_list run $run failed" >&2
}

if [ "$libs" != tride ]; then
    if [ ! -x "$filament_bin/matc" ] || [ ! -x "$filament_bin/basisu" ]; then
        echo "no matc or basisu in $filament_bin: run scenekit-swift/build-xcframework.sh" >&2
        exit 1
    fi
    run_logged "$out/cargo.log" cargo build --release --manifest-path "$repo/core/Cargo.toml" -p sk-matgen -p sk-pack
    run_logged "$out/cargo.log" cargo build --release --manifest-path "$repo/scenekit-tride-converter/Cargo.toml" --bin scenekit-tride-converter
fi

for lib in $libs; do
    build_app "$lib"
done

if [ "$scenario" = heat ]; then
    for name in ${scenes//,/ }; do
        for run in $(seq 1 "$runs"); do
            order="$(echo "$libs" | awk '{ for (i = NF; i > 0; i--) printf "%s ", $i }')"
            [ $((run % 2)) = 0 ] && order="$libs"
            for lib in $order; do
                use "$lib"
                launch "$lib" "$name" "$run"
            done
        done
    done
    python3 "$here/heat_report.py" "$out" --trd-dir "$trd_dir" --rest "$rest" --work "$heat_work" --finale "$finale" --fps "$fps" --scale "$scale"
    echo "results: $out" >&2
    exit 0
elif [ "$scenario" = cold ] || [ "$scenario" = soak ]; then
    for lib in $libs; do
        use "$lib"
        for run in $(seq 1 "$runs"); do
            for name in ${scenes//,/ }; do
                launch "$lib" "$name" "$run"
            done
        done
    done
else
    for run in $(seq 1 "$runs"); do
        order="$libs"
        if [ $((run % 2)) = 0 ]; then
            order="$(echo "$libs" | awk '{ for (i = NF; i > 0; i--) printf "%s ", $i }')"
        fi
        for lib in $order; do
            use "$lib"
            launch "$lib" "$scenes" "$run"
        done
    done
fi

python3 "$here/compare.py" "$out"
echo "results: $out" >&2
