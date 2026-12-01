# face-bridge (open reconstruction)

An open-source AIDL face HAL that exposes
`android.hardware.biometrics.face.IFace/default` (AIDL v3). The long-term goal
is to translate AIDL calls to a vendor HIDL face implementation instead of
shipping the original stripped bridge binary.

Status: **working service skeleton**. `getSensorProps`, `createSession`,
`ISession.close` and the AIDL interface-version transaction are implemented.
The vendor HIDL connection, camera preview bridge and license patching are not
implemented yet.

## Verified now

- Registers `android.hardware.biometrics.face.IFace/default` with binder NDK.
- Marked VINTF-stable.
- Answers `getInterfaceVersion` with `3`.
- `getSensorProps` returns one placeholder `SensorProps` (IR, HAL-managed
  preview, 640x480) using the exact AIDL parcel layout.
- `createSession` reads `sensorId`, `userId` and the callback binder, returns an
  `ISession` binder.
- `ISession.close` is acknowledged and sends `onSessionClosed` to the callback.
- Other `ISession` methods return `EX_UNSUPPORTED_OPERATION`.

## Layout

- `aidl/` - vendored AOSP AIDL definitions and generation notes
- `src/main.rs` - Rust binder service (binder NDK C API)
- `res/` - init rc and VINTF manifest fragment
- `docs/analysis.md` - verified interface facts, parcel layout, remaining gaps
- `dist/` - build output

## Build

```sh
cd ~/oplus/face
rustc --crate-type bin -C linker=clang \
  -C link-arg=-L/system/lib64 \
  -C link-arg=-lbinder_ndk -C link-arg=-llog -C link-arg=-ldl \
  -o dist/android.hardware.biometrics.face-service.default src/main.rs
```

Verify the parcel layout (runs on-device, does not touch servicemanager):

```sh
LD_LIBRARY_PATH=/system/lib64 CARGO_NET_OFFLINE=true \
RUSTFLAGS="-C linker=clang -C link-arg=-L/system/lib64" cargo test
```

## Install paths

- `vendor/bin/hw/android.hardware.biometrics.face-service.default`
- `vendor/etc/init/android.hardware.biometrics.face-service.default.rc`
- `vendor/etc/vintf/manifest/manifest_face_bridge.xml`
- optional: `system/etc/init/init.facebridge.rc` for `/data/vendor_de/0/facedata`

The binary must be labelled `u:object_r:hal_face_default_exec:s0`. Contexts,
device manifest inclusion and SELinux policy are left to the integrator.

## Roadmap

1. Read real sensor properties from configuration instead of placeholders.
2. Connect `ISession` operations to the vendor HIDL `IBiometricsFace`.
3. Forward HIDL callbacks to `ISessionCallback`.
4. Implement the camera preview surface bridge.
5. Replace vendor license/GOT patching with a device-neutral mechanism.
6. Add SELinux policy notes and a device manifest example.

## Credits

Interface definitions are vendored from AOSP (Apache-2.0). No vendor code is
copied; this is an independent reconstruction.
