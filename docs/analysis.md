# Analysis notes (verified)

Source of evidence: the shipped bridge binary
`vendor/bin/hw/android.hardware.biometrics.face-service.default` (~1 MB,
ELF64 AArch64, Rust, stripped), the target ROM tree, the vendored AOSP AIDL
definitions, and generated AIDL reference output. Tools used: `readelf`,
`strings`, `radare2`, `aidl`, `rustc`.

## Service identity

- Binder service: `android.hardware.biometrics.face.IFace/default`
- VINTF: AIDL `android.hardware.biometrics.face`, version `3`, `IFace/default`
- rc: `class hal`, `user system`, `group system camera input`
- NEEDED: `libc++_shared.so`, `libc.so`, `libdl.so`, `liblog.so`
- interpreter: `/system/bin/linker64`
- data directory: `/data/vendor_de/0/facedata`

The target compatibility matrix already lists AIDL
`android.hardware.biometrics.face` `IFace/default` versions `1-3` as optional.

## AIDL surface

Vendored definitions live under `aidl/`. AIDL transaction codes are fixed by
the frozen interface order, not by the current source line order.

`IFace`
- `getSensorProps` = 1
- `createSession(in int sensorId, in int userId, in ISessionCallback cb)` = 2
- `getInterfaceVersion` = `FIRST_CALL_TRANSACTION + 16777214`

`ISession` (selected codes)
- `enroll` = 4, `authenticate` = 5, `detectInteraction` = 6
- `enumerateEnrollments` = 7, `removeEnrollments` = 8
- `getFeatures` = 9, `setFeature` = 10
- `getAuthenticatorId` = 11, `invalidateAuthenticatorId` = 12
- `resetLockout` = 13, `close` = 14
- `authenticateWithContext` = 15, `enrollWithContext` = 16
- `detectInteractionWithContext` = 17, `onContextChanged` = 18
- `enrollWithOptions` = 19

`ISessionCallback` (callback codes used so far)
- `onSessionClosed` = `FIRST_CALL_TRANSACTION + 18`

## SensorProps wire format

AIDL v3 structured parcelables use a 4-byte size prefix. A nested parcelable
field is written as `int32 1` (non-null), then the size prefix, then fields.
An array is `int32 count`, then each element as `int32 1` + parcelable body.
Strings are written with `AParcel_writeString` (UTF-8 bytes, matching the NDK
helper). `@Backing(type="byte")` enums use one byte. Booleans are `int32`.

`getSensorProps` reply:
`status header`, `SensorProps[] count`, then per element:
`1`, size, `CommonProps` as `1` + size + fields, `FaceSensorType` byte,
`halControlsPreview` bool, `previewDisplayId` int, `enrollPreviewWidth` int,
`enrollPreviewHeight` int, three floats, `supportsDetectInteraction` bool.

`CommonProps` fields: `sensorId` int, `sensorStrength` byte,
`maxEnrollmentsPerUser` int, `ComponentInfo[]`.
`ComponentInfo` fields: five strings (`componentId`, `hardwareVersion`,
`firmwareVersion`, `serialNumber`, `softwareVersion`).

Enum values: `SensorStrength` CONVENIENCE=0, WEAK=1, STRONG=2.
`FaceSensorType` UNKNOWN=0, RGB=1, IR=2.

`createSession` input: `int32 sensorId`, `int32 userId`, strong binder.
`createSession` reply: status header, then a strong binder for `ISession`.

## Native bridge behaviour (from strings)

- dlopen target candidates: `/vendor/lib64/hw/face.default.so`,
  `/odm/lib64/hw/face.default.so`, `/vendor/lib64/hw/face.mt6789.so`
- patches `ACameraManager_openCamera` GOT entry
- patches license/protector symbols in `libstfaceunlockppl.so`
  (`st_face_init_license`, `is_licensed`)
- camera preview surface bridge for enrollment, frames written to
  `/data/vendor_de/0/facedata/faceIdEnroll.yuv`
- template file: `/data/vendor_de/0/facedata/template_file.data`
- camera selection files: `cameraChoose.txt`

These patches are vendor-specific and are **not** implemented here.

## Current implementation (verified by build only)

- The service uses the binder NDK C API directly and links `libbinder_ndk.so`.
- `getSensorProps`, `createSession`, `ISession.close` and interface-version
  transactions are dispatched.
- Sensor properties are placeholders: sensor 0, STRONG, one enrollment,
  component `face-bridge`, IR, HAL-managed preview, 640x480, no interaction
  detection.
- Other `ISession` methods return `EX_UNSUPPORTED_OPERATION`.
- The binary has not been installed or executed on the target device in this
  session. Runtime behaviour and SELinux access are unverified.

## Known gaps

- No connection to the vendor HIDL `IBiometricsFace` implementation yet.
- HIDL <-> AIDL callback mapping is not implemented.
- Camera preview surface bridging is not implemented.
- Vendor license/GOT patches are not reproduced.
- Sensor properties are not read from configuration or hardware.
- SELinux policy for the bridge server/client is not provided.
