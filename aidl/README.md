# AIDL sources

These files are vendored from the Android Open Source Project
(`platform/hardware/interfaces` and `platform/frameworks/native`), Apache-2.0,
with package paths preserved.

Included:

- `android/hardware/biometrics/face` (IFace, ISession, ISessionCallback, parcelables)
- `android/hardware/biometrics/common` (CommonProps, ComponentInfo, SensorStrength, ...)
- `android/hardware/common/NativeHandle.aidl`
- `android/hardware/keymaster/HardwareAuthToken.aidl` and dependencies
- `android/view/Surface.aidl`

Validate the tree:

```sh
aidl --dumpapi --structured --stability=vintf --version=3 \
  --out="$HOME/wok/aidlout" -I aidl \
  aidl/android/hardware/biometrics/face/IFace.aidl
```

Generate NDK C++ headers for reference:

```sh
aidl --lang=ndk --structured --stability=vintf --version=3 \
  -I aidl -h "$HOME/wok/ndkgen" -o "$HOME/wok/ndkgen" \
  aidl/android/hardware/biometrics/face/IFace.aidl
```

The Rust service does not consume generated AIDL code; it writes and reads the
same wire format directly with the binder NDK C API.
