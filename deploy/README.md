# face bridge vendor overlay

Vendor overlay that exposes `android.hardware.biometrics.face.IFace/default`
(AIDL v3) using the provided face bridge binary and its matching
`face.default.so`.

## Files

- `vendor/bin/hw/android.hardware.biometrics.face-service.default`
- `vendor/lib64/hw/face.default.so`
- `vendor/etc/init/android.hardware.biometrics.face-service.default.rc`
- `vendor/etc/vintf/manifest/manifest_face_default.xml` (AIDL v3, replaces stock HIDL)

## Apply

Against an unpacked vendor root:

```sh
sh install.sh /path/to/vendor/root
```

On a live device with the same layout (`/` so SELinux relabel and service
restart run):

```sh
sh install.sh /
```

The script also disables the stock HIDL face service rc and appends the
`hal_face_default_exec` file_contexts rule.

## Notes

- Uses the bundle's `face.default.so`; the bridge's patch offsets match this
  library, not the stock one.
- Data dir: `/data/vendor_de/0/facedata`.
- Runtime behaviour and SELinux access were not tested here.
