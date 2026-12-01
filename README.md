# face-bridge (open reconstruction)

An independent Rust implementation of the Android face biometric HAL
`android.hardware.biometrics.face.IFace/default` (AIDL v3).

Status: **working service skeleton**. `getSensorProps`, `createSession`,
`ISession.close` and the AIDL interface version/hash transactions are
implemented. The vendor HAL connection, camera preview bridge and license
patching are not implemented yet.

## Verified now

- Registers `android.hardware.biometrics.face.IFace/default` with binder NDK.
- Marked VINTF-stable.
- Answers `getInterfaceVersion` with `3` and the interface hash.
- `getSensorProps` returns one placeholder `SensorProps` (IR, HAL-managed
  preview, 640x480) using the AIDL parcel layout.
- `createSession` reads `sensorId`, `userId` and the callback binder, returns an
  `ISession` binder.
- `ISession.close` is acknowledged and sends `onSessionClosed` to the callback.
- Other `ISession` methods return `EX_UNSUPPORTED_OPERATION`.

## Layout

- `aidl/` - vendored AOSP AIDL definitions
- `src/main.rs` - Rust binder service (binder NDK C API)
- `docs/analysis.md` - verified interface facts and remaining gaps
- `deploy/` - vendor overlay and installer

## Build

Build against an Android NDK / clang toolchain for AArch64, linking
`libbinder_ndk`, `liblog` and `libdl`:

```sh
rustc --crate-type bin -C linker=aarch64-linux-android-clang \
  -C link-arg=-lbinder_ndk -C link-arg=-llog -C link-arg=-ldl \
  -o android.hardware.biometrics.face-service.default src/main.rs
```

## Install paths

- `vendor/bin/hw/android.hardware.biometrics.face-service.default`
- `vendor/etc/init/android.hardware.biometrics.face-service.default.rc`
- `vendor/etc/vintf/manifest/manifest_face_bridge.xml`

The binary must be labelled `u:object_r:hal_face_default_exec:s0`. Contexts,
device manifest inclusion and SELinux policy are left to the integrator.

## Credits

Interface definitions are vendored from AOSP (Apache-2.0). No vendor code is
copied; this is an independent reconstruction.
