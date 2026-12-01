#!/system/bin/sh
# Deploy the AIDL face bridge into a vendor tree or a DNA_LAST dump.
# Usage: install.sh [TARGET_ROOT]
#   TARGET_ROOT defaults to /data/DNA/DNA_LAST
set -eu

SRC="$(cd "$(dirname "$0")" && pwd)"
TARGET="${1:-/data/DNA/DNA_LAST}"

if [ ! -d "$TARGET/vendor" ]; then
    echo "error: $TARGET/vendor not found" >&2
    exit 1
fi

echo "installing into $TARGET"

# 1. service binary + matching vendor HAL
install -D -m 0755 "$SRC/vendor/bin/hw/android.hardware.biometrics.face-service.default" \
    "$TARGET/vendor/bin/hw/android.hardware.biometrics.face-service.default"
install -D -m 0644 "$SRC/vendor/lib64/hw/face.default.so" \
    "$TARGET/vendor/lib64/hw/face.default.so"

# 2. init + vintf (AIDL v3 replaces the stock HIDL manifest)
install -D -m 0644 "$SRC/vendor/etc/init/android.hardware.biometrics.face-service.default.rc" \
    "$TARGET/vendor/etc/init/android.hardware.biometrics.face-service.default.rc"
install -D -m 0644 "$SRC/vendor/etc/vintf/manifest/manifest_face_default.xml" \
    "$TARGET/vendor/etc/vintf/manifest/manifest_face_default.xml"

# 3. keep the stock HIDL service from competing with the AIDL one
for rc in "$TARGET/vendor/etc/init/android.hardware.biometrics.face@1.0-service.rc"; do
    if [ -f "$rc" ] && [ ! -f "$rc.disabled" ]; then
        mv "$rc" "$rc.disabled"
        echo "disabled $(basename "$rc")"
    fi
done

# 4. SELinux label for the new exec path
FC="$TARGET/vendor/etc/selinux/vendor_file_contexts"
LINE='/(vendor|system/vendor)/bin/hw/android\.hardware\.biometrics\.face-service\.default u:object_r:hal_face_default_exec:s0'
if [ -f "$FC" ] && ! grep -qF "$LINE" "$FC"; then
    printf '\n%s\n' "$LINE" >> "$FC"
    echo "added file_contexts entry"
fi

# 5. live device only: relabel and restart
if [ "$TARGET" = "/" ] || [ "$TARGET" = "" ]; then
    command -v restorecon >/dev/null 2>&1 && restorecon -v \
        /vendor/bin/hw/android.hardware.biometrics.face-service.default || true
    setprop ctl.stop vendor.face-default 2>/dev/null || true
    setprop ctl.start vendor.face-default 2>/dev/null || true
fi

echo "done"
