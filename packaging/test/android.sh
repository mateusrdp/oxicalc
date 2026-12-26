#!/usr/bin/env bash
# Start an Android package in an emulator and use its keypad, on a small and a
# large screen and with the phone on its side:
#   packaging/test/android.sh <file>.apk <system image>
#   target/screenshots/android-*.png
# The result of a calculation is read back from the app's own state file.
set -euo pipefail
cd "$(dirname "$0")/../.."
apk=$1
image=$2
app_id=io.github.mateusrdp.oxicalc
state=/data/data/$app_id/files
screenshots=target/screenshots
export PATH=$ANDROID_HOME/platform-tools:$ANDROID_HOME/emulator:$ANDROID_HOME/cmdline-tools/latest/bin:$PATH
# avdmanager and the emulator disagree on the default.
export ANDROID_AVD_HOME=$PWD/target/avd
mkdir -p "$screenshots" "$ANDROID_AVD_HOME"
trap 'adb emu kill >/dev/null 2>&1 || true' EXIT

fail() {
    echo "::error::android.sh: $1" >&2
    timeout 10 adb exec-out screencap -p > "$screenshots/android-failure.png" || true
    timeout 10 adb logcat -d | grep -E "InputDispatcher|InputManager|oxicalc|slint|Rust|WindowManager" | tail -120 >&2 || true
    exit 1
}

# Here, because the emulator starts one too, and two at a time fail.
adb start-server
avdmanager --silent create avd --force --name oxicalc --package "$image" <<< no
# The emulator announces on its output that Android has started.
exec 3< <(exec emulator -avd oxicalc -no-window -no-audio -no-boot-anim -no-snapshot \
    -no-metrics -gpu swiftshader_indirect -cores 2 -memory 2048 2>&1 |
    tee target/emulator.log)
timeout 300 grep -q -i 'boot completed' <&3 || { cat target/emulator.log; fail "the emulator did not start"; }
cat <&3 >/dev/null &
# The test reads and writes the app's private files. Right after booting, the
# connection can still drop, and becoming root restarts it, so ask until it holds.
is_root() {
    timeout 20 adb wait-for-device root && timeout 20 adb wait-for-device &&
        [[ $(timeout 20 adb shell id -u) == 0 ]]
}
for attempt in {1..10}; do
    is_root && break
    ((attempt < 10)) || fail "no root access to the emulator"
    sleep 2
done
adb install "$apk"
# Until everything started by booting is done, the home screen can still come up
# over the app.
adb shell am wait-for-broadcast-idle >/dev/null
# Screenshots should not show a rotation half done.
for animation in window_animation_scale transition_animation_scale animator_duration_scale; do
    adb shell settings put global "$animation" 0
done

# Screen sizes are in units of 1/160 inch, as in the layout.
scale=2
screen() {
    width=$1 height=$2
    local tab=0.06
    [[ $3 != scientific ]] || tab=0.19
    adb shell am force-stop "$app_id"
    adb shell wm density $((160 * scale))
    adb shell wm size $((width * scale))x$((height * scale))
    adb shell am start -W -n "$app_id/android.app.NativeActivity" | tee "$screenshots/start.txt"
    grep -q 'Status: ok' "$screenshots/start.txt" || fail "the app did not start"
    # The app has what is between the two system bars.
    top=$(bar 's/.*type=statusBars.*frame=\[0,0\]\[[0-9]+,([0-9]+)\].*/\1/p')
    bottom=$(bar 's/.*type=navigationBars.*frame=\[[0-9]+,([0-9]+)\].*/\1/p')
    # For a while after the start, Android still sends taps to the window behind
    # and tells nobody when that ends. Choosing the mode that is already on changes
    # nothing, but the app saves it, which shows that taps arrive.
    adb shell rm -f "$state/config.toml"
    timeout 30 adb shell "until [ -e $state/config.toml ]; do
        input tap $(across $tab) $(((top + 30) * scale)); done" || fail "the app takes no taps"
}

# An edge of a system bar, picked by a sed command.
bar() {
    echo $(($(adb shell dumpsys window displays | sed -nE "$1" | head -n 1) / scale))
}

# A fraction of the app's width, which has a margin of 8.
across() {
    awk "BEGIN { print int((8 + $1 * ($width - 16)) * $scale) }"
}

# Tap a key of basic mode: its row, counted from below, and its middle as a
# fraction of the width. Rows are 48 high there.
key() {
    adb shell input tap "$(across "$2")" $(((bottom - 8 - 48 * $1 - 22) * scale))
}

screenshot() {
    adb exec-out screencap -p > "$screenshots/android-$1.png"
}

# 7 × 6 ENTER M+, up to the moment when the app has saved the memory by moving
# the new file into place.
calculate() {
    exec 4< <(exec timeout 30 adb shell inotifyd - "$state:y")
    key 4 0.09
    key 3 0.64
    key 3 0.47
    key 0 0.80
    key 5 0.88
    grep -q variables <&4 || fail "nothing was saved"
}

variable() {
    adb shell cat "$state/variables.toml" | tr -d '\r' | sed -n "s/^$1 = //p"
}

# Store the last result in a variable, typed on the keyboard, and compare it. An
# error or a text that went elsewhere leaves another value there, or none.
expect_result() {
    adb shell input keycombination CTRL_LEFT S
    adb shell input text "$1"
    timeout 30 adb shell "until grep -q '^$1 = ' $state/variables.toml; do sleep 0.2; done" ||
        fail "the result was not stored in $1"
    [[ $(variable "$1") == "$2" ]] || fail "the result in $1 is '$(variable "$1")' instead of $2"
}

screen 360 640 basic
calculate
screenshot small
[[ $(variable m) == 42 ]] || fail "7 × 6 gave '$(variable m)' in the memory instead of 42"
screen 800 1280 basic
calculate
screenshot large
[[ $(variable m) == 84 ]] || fail "the memory is '$(variable m)' instead of 84 after a restart"

# The tightest layout, upright and on its side.
screen 360 640 scientific
screenshot scientific

# Exact results, typed as on an attached keyboard. The picture shows whether the
# system has all the signs that they are written with.
adb shell input keycombination CTRL_LEFT F
adb shell input text pi/2+pi/3
adb shell input keyevent ENTER
expect_result a '"5π/6"'
adb shell input keycombination CTRL_LEFT P
adb shell input text 1,-1,-1,-2,2,2
adb shell input keyevent ENTER
adb shell cat "$state/config.toml" | grep -q 'number_format = "frac"' || fail "Ctrl+F did not switch to exact results"
screenshot exact

# Complex results as r∠θ, chosen in Setup. They bring the most keys to a row.
adb shell input keycombination CTRL_LEFT M
adb shell input keyevent DPAD_DOWN DPAD_DOWN DPAD_DOWN DPAD_DOWN DPAD_DOWN DPAD_RIGHT DPAD_RIGHT ESCAPE
adb shell input text 1+i
adb shell input keyevent ENTER
adb shell cat "$state/config.toml" | grep -q 'complex_results = "polar"' || fail "Setup did not switch to r∠θ"
screenshot complex
# The system's keyboard would cover the keypad, and take the keys from the panels.
if adb shell dumpsys input_method | grep -E 'm(Is)?Input(View)?Shown=true'; then
    fail "the system's keyboard is open"
fi
# Nothing of what was typed into the panels may be left in the line before it.
expect_result b '"1+i"'

adb shell settings put system accelerometer_rotation 0
adb shell settings put system user_rotation 1
adb shell am wait-for-broadcast-idle >/dev/null
screenshot landscape
