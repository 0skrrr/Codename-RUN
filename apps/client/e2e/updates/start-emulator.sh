#!/usr/bin/env bash
set -euo pipefail

SYSTEM_IMAGE="system-images;android-36;google_apis;x86_64"
AVD_NAME="updates"
TOOLS="$ANDROID_HOME/cmdline-tools/latest/bin"

echo 'KERNEL=="kvm", GROUP="kvm", MODE="0666", OPTIONS+="static_node=kvm"' \
  | sudo tee /etc/udev/rules.d/99-kvm.rules
sudo udevadm control --reload-rules
sudo udevadm trigger --name-match=kvm

ANDROID_AVD_HOME="$(mktemp -d)"
export ANDROID_AVD_HOME
(yes || true) | "$TOOLS/sdkmanager" --install emulator platform-tools "$SYSTEM_IMAGE" > /dev/null
echo no | "$TOOLS/avdmanager" create avd --name "$AVD_NAME" --package "$SYSTEM_IMAGE" --device pixel_6
nohup "$ANDROID_HOME/emulator/emulator" -avd "$AVD_NAME" -no-window -no-audio -no-boot-anim \
  -no-snapshot -gpu swiftshader > "$ANDROID_AVD_HOME/emulator.log" 2>&1 &
timeout 300 "$ANDROID_HOME/platform-tools/adb" wait-for-device shell \
  'while [ "$(getprop sys.boot_completed)" != 1 ]; do sleep 1; done'
