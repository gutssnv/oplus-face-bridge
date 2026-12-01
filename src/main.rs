#![allow(improper_ctypes)]

use std::ffi::CString;
use std::os::raw::{c_char, c_int, c_void};
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicPtr, Ordering};

#[repr(C)]
struct AIBinder {}
#[repr(C)]
struct AIBinder_Class {}
#[repr(C)]
struct AParcel {}
#[repr(C)]
struct AStatus {}

type OnCreate = Option<unsafe extern "C" fn(*mut c_void) -> *mut c_void>;
type OnDestroy = Option<unsafe extern "C" fn(*mut c_void)>;
type OnTransact =
    Option<unsafe extern "C" fn(*mut AIBinder, u32, *const AParcel, *mut AParcel) -> c_int>;

#[link(name = "binder_ndk")]
extern "C" {
    fn AIBinder_Class_define(
        interface_descriptor: *const c_char,
        on_create: OnCreate,
        on_destroy: OnDestroy,
        on_transact: OnTransact,
    ) -> *mut AIBinder_Class;
    fn AIBinder_new(clazz: *const AIBinder_Class, args: *mut c_void) -> *mut AIBinder;
    fn AIBinder_getUserData(binder: *mut AIBinder) -> *mut c_void;
    fn AIBinder_decStrong(binder: *mut AIBinder);
    fn AIBinder_markVintfStability(binder: *mut AIBinder);
    fn AIBinder_associateClass(binder: *mut AIBinder, clazz: *const AIBinder_Class) -> bool;
    fn AIBinder_prepareTransaction(binder: *mut AIBinder, input: *mut *mut AParcel) -> c_int;
    fn AIBinder_transact(
        binder: *mut AIBinder,
        code: u32,
        input: *mut *mut AParcel,
        output: *mut *mut AParcel,
        flags: u32,
    ) -> c_int;
    fn AServiceManager_addService(binder: *mut AIBinder, name: *const c_char) -> c_int;
    fn ABinderProcess_setThreadPoolMaxThreadCount(num_threads: u32) -> bool;
    fn ABinderProcess_startThreadPool();
    fn ABinderProcess_joinThreadPool();
}

#[link(name = "binder_ndk")]
extern "C" {
    fn AParcel_writeStatusHeader(parcel: *mut AParcel, status: *const AStatus) -> c_int;
    fn AParcel_writeInt32(parcel: *mut AParcel, value: i32) -> c_int;
    fn AParcel_writeByte(parcel: *mut AParcel, value: i8) -> c_int;
    fn AParcel_writeBool(parcel: *mut AParcel, value: bool) -> c_int;
    fn AParcel_writeFloat(parcel: *mut AParcel, value: f32) -> c_int;
    fn AParcel_writeString(parcel: *mut AParcel, value: *const c_char, length: i32) -> c_int;
    fn AParcel_writeStrongBinder(parcel: *mut AParcel, binder: *mut AIBinder) -> c_int;
    fn AParcel_readInt32(parcel: *const AParcel, value: *mut i32) -> c_int;
    #[cfg(test)]
    fn AParcel_readByte(parcel: *const AParcel, value: *mut i8) -> c_int;
    #[cfg(test)]
    fn AParcel_readBool(parcel: *const AParcel, value: *mut bool) -> c_int;
    #[cfg(test)]
    fn AParcel_readFloat(parcel: *const AParcel, value: *mut f32) -> c_int;
    fn AParcel_readStrongBinder(parcel: *const AParcel, binder: *mut *mut AIBinder) -> c_int;
    #[cfg(test)]
    fn AParcel_create() -> *mut AParcel;
    fn AParcel_getDataPosition(parcel: *const AParcel) -> i32;
    fn AParcel_setDataPosition(parcel: *const AParcel, position: i32) -> c_int;
    fn AParcel_delete(parcel: *mut AParcel);
    fn AStatus_newOk() -> *mut AStatus;
    fn AStatus_fromExceptionCode(code: i32) -> *mut AStatus;
    fn AStatus_delete(status: *mut AStatus);
}

#[link(name = "log")]
extern "C" {
    fn __android_log_print(prio: c_int, tag: *const c_char, fmt: *const c_char, ...);
}

const STATUS_OK: c_int = 0;
const STATUS_UNKNOWN_TRANSACTION: c_int = -74;
const EX_UNSUPPORTED_OPERATION: i32 = -7;
const INTERFACE_VERSION: i32 = 3;
const VERSION_TRANSACTION: u32 = 1 + 16777214;

const IFACE_GET_SENSOR_PROPS: u32 = 1;
const IFACE_CREATE_SESSION: u32 = 2;

const SESSION_CLOSE: u32 = 1 + 13;
const CALLBACK_ON_SESSION_CLOSED: u32 = 1 + 18;

static CALLBACK_CLASS: AtomicPtr<AIBinder_Class> = AtomicPtr::new(ptr::null_mut());

fn log_line(msg: &str) {
    let tag = CString::new("faceBridge").unwrap();
    let line = CString::new(msg).unwrap();
    unsafe {
        __android_log_print(4, tag.as_ptr(), b"%s\0".as_ptr() as *const c_char, line.as_ptr());
    }
}

macro_rules! log_info {
    ($($arg:tt)*) => {{
        log_line(&format!($($arg)*));
    }};
}

fn check(status: c_int) -> Result<(), c_int> {
    if status == STATUS_OK {
        Ok(())
    } else {
        Err(status)
    }
}

unsafe fn write_status_ok(parcel: *mut AParcel) -> c_int {
    let status = AStatus_newOk();
    let result = AParcel_writeStatusHeader(parcel, status);
    AStatus_delete(status);
    result
}

unsafe fn write_status_unsupported(parcel: *mut AParcel) -> c_int {
    let status = AStatus_fromExceptionCode(EX_UNSUPPORTED_OPERATION);
    let result = AParcel_writeStatusHeader(parcel, status);
    AStatus_delete(status);
    result
}

unsafe fn write_parcelable<F>(parcel: *mut AParcel, body: F) -> Result<(), c_int>
where
    F: FnOnce() -> Result<(), c_int>,
{
    let start = AParcel_getDataPosition(parcel);
    check(AParcel_writeInt32(parcel, 0))?;
    body()?;
    let end = AParcel_getDataPosition(parcel);
    check(AParcel_setDataPosition(parcel, start))?;
    check(AParcel_writeInt32(parcel, end - start))?;
    check(AParcel_setDataPosition(parcel, end))?;
    Ok(())
}

unsafe fn write_string(parcel: *mut AParcel, value: &str) -> Result<(), c_int> {
    check(AParcel_writeString(
        parcel,
        value.as_ptr() as *const c_char,
        value.len() as i32,
    ))
}

unsafe fn write_component_info(parcel: *mut AParcel) -> Result<(), c_int> {
    write_parcelable(parcel, || {
        write_string(parcel, "face-bridge")?;
        write_string(parcel, "")?;
        write_string(parcel, "")?;
        write_string(parcel, "")?;
        write_string(parcel, "")?;
        Ok(())
    })
}

unsafe fn write_sensor_props(parcel: *mut AParcel) -> Result<(), c_int> {
    check(AParcel_writeInt32(parcel, 1))?;
    check(AParcel_writeInt32(parcel, 1))?;
    write_parcelable(parcel, || {
        check(AParcel_writeInt32(parcel, 1))?;
        write_parcelable(parcel, || {
            check(AParcel_writeInt32(parcel, 0))?;
            check(AParcel_writeByte(parcel, 2))?;
            check(AParcel_writeInt32(parcel, 1))?;
            check(AParcel_writeInt32(parcel, 1))?;
            check(AParcel_writeInt32(parcel, 1))?;
            write_component_info(parcel)?;
            Ok(())
        })?;
        check(AParcel_writeByte(parcel, 2))?;
        check(AParcel_writeBool(parcel, true))?;
        check(AParcel_writeInt32(parcel, 0))?;
        check(AParcel_writeInt32(parcel, 640))?;
        check(AParcel_writeInt32(parcel, 480))?;
        check(AParcel_writeFloat(parcel, 0.0))?;
        check(AParcel_writeFloat(parcel, 0.0))?;
        check(AParcel_writeFloat(parcel, 1.0))?;
        check(AParcel_writeBool(parcel, false))?;
        Ok(())
    })
}

#[allow(dead_code)]
struct Session {
    sensor_id: i32,
    user_id: i32,
    callback: *mut AIBinder,
    closed: AtomicBool,
}

unsafe impl Send for Session {}
unsafe impl Sync for Session {}

unsafe extern "C" fn iface_on_create(args: *mut c_void) -> *mut c_void {
    args
}

unsafe extern "C" fn iface_on_destroy(_user: *mut c_void) {}

unsafe extern "C" fn iface_on_transact(
    _binder: *mut AIBinder,
    code: u32,
    data: *const AParcel,
    reply: *mut AParcel,
) -> c_int {
    match code {
        IFACE_GET_SENSOR_PROPS => {
            if let Err(status) = check(write_status_ok(reply)) {
                return status;
            }
            match write_sensor_props(reply) {
                Ok(()) => STATUS_OK,
                Err(status) => status,
            }
        }
        IFACE_CREATE_SESSION => {
            let mut sensor_id = 0i32;
            if let Err(status) = check(AParcel_readInt32(data, &mut sensor_id)) {
                return status;
            }
            let mut user_id = 0i32;
            if let Err(status) = check(AParcel_readInt32(data, &mut user_id)) {
                return status;
            }
            let mut callback: *mut AIBinder = ptr::null_mut();
            if let Err(status) = check(AParcel_readStrongBinder(data, &mut callback)) {
                return status;
            }

            let session = Box::into_raw(Box::new(Session {
                sensor_id,
                user_id,
                callback,
                closed: AtomicBool::new(false),
            }));
            let binder = AIBinder_new(SESSION_CLASS.load(Ordering::Acquire), session as *mut c_void);
            if binder.is_null() {
                if !callback.is_null() {
                    AIBinder_decStrong(callback);
                }
                drop(Box::from_raw(session));
                return write_status_unsupported(reply);
            }
            AIBinder_markVintfStability(binder);
            if let Err(status) = check(write_status_ok(reply)) {
                AIBinder_decStrong(binder);
                return status;
            }
            let write = AParcel_writeStrongBinder(reply, binder);
            AIBinder_decStrong(binder);
            write
        }
        VERSION_TRANSACTION => {
            if let Err(status) = check(write_status_ok(reply)) {
                return status;
            }
            AParcel_writeInt32(reply, INTERFACE_VERSION)
        }
        _ => STATUS_UNKNOWN_TRANSACTION,
    }
}

unsafe extern "C" fn session_on_create(args: *mut c_void) -> *mut c_void {
    args
}

unsafe extern "C" fn session_on_destroy(user: *mut c_void) {
    if user.is_null() {
        return;
    }
    let session = Box::from_raw(user as *mut Session);
    if !session.callback.is_null() {
        AIBinder_decStrong(session.callback);
    }
}

unsafe fn notify_session_closed(callback: *mut AIBinder) {
    if callback.is_null() {
        return;
    }
    let class = CALLBACK_CLASS.load(Ordering::Acquire);
    if !class.is_null() {
        AIBinder_associateClass(callback, class);
    }
    let mut input: *mut AParcel = ptr::null_mut();
    if AIBinder_prepareTransaction(callback, &mut input) != STATUS_OK {
        log_info!("onSessionClosed: prepareTransaction failed");
        return;
    }
    let mut output: *mut AParcel = ptr::null_mut();
    let status = AIBinder_transact(
        callback,
        CALLBACK_ON_SESSION_CLOSED,
        &mut input,
        &mut output,
        STATUS_OK as u32,
    );
    if !output.is_null() {
        AParcel_delete(output);
    }
    if status != STATUS_OK {
        log_info!("onSessionClosed: transact failed {}", status);
    }
}

unsafe extern "C" fn session_on_transact(
    binder: *mut AIBinder,
    code: u32,
    _data: *const AParcel,
    reply: *mut AParcel,
) -> c_int {
    let user = AIBinder_getUserData(binder);
    if user.is_null() {
        return write_status_unsupported(reply);
    }
    let session = user as *mut Session;
    match code {
        SESSION_CLOSE => {
            let first = !(*session).closed.swap(true, Ordering::SeqCst);
            if let Err(status) = check(write_status_ok(reply)) {
                return status;
            }
            if first {
                notify_session_closed((*session).callback);
            }
            STATUS_OK
        }
        VERSION_TRANSACTION => {
            if let Err(status) = check(write_status_ok(reply)) {
                return status;
            }
            AParcel_writeInt32(reply, INTERFACE_VERSION)
        }
        _ => write_status_unsupported(reply),
    }
}

unsafe extern "C" fn callback_on_create(args: *mut c_void) -> *mut c_void {
    args
}

unsafe extern "C" fn callback_on_destroy(_user: *mut c_void) {}

unsafe extern "C" fn callback_on_transact(
    _binder: *mut AIBinder,
    _code: u32,
    _data: *const AParcel,
    _reply: *mut AParcel,
) -> c_int {
    STATUS_UNKNOWN_TRANSACTION
}

static SESSION_CLASS: AtomicPtr<AIBinder_Class> = AtomicPtr::new(ptr::null_mut());

fn define_class(descriptor: &str, on_create: OnCreate, on_destroy: OnDestroy, on_transact: OnTransact) -> *mut AIBinder_Class {
    let descriptor = CString::new(descriptor).unwrap();
    unsafe { AIBinder_Class_define(descriptor.as_ptr(), on_create, on_destroy, on_transact) }
}

fn main() {
    unsafe {
        let iface_class = define_class(
            "android.hardware.biometrics.face.IFace",
            Some(iface_on_create),
            Some(iface_on_destroy),
            Some(iface_on_transact),
        );
        let session_class = define_class(
            "android.hardware.biometrics.face.ISession",
            Some(session_on_create),
            Some(session_on_destroy),
            Some(session_on_transact),
        );
        let callback_class = define_class(
            "android.hardware.biometrics.face.ISessionCallback",
            Some(callback_on_create),
            Some(callback_on_destroy),
            Some(callback_on_transact),
        );
        if iface_class.is_null() || session_class.is_null() || callback_class.is_null() {
            log_info!("AIBinder_Class_define failed");
            std::process::exit(1);
        }
        SESSION_CLASS.store(session_class, Ordering::Release);
        CALLBACK_CLASS.store(callback_class, Ordering::Release);

        let name = CString::new("android.hardware.biometrics.face.IFace/default").unwrap();
        let binder = AIBinder_new(iface_class, ptr::null_mut());
        if binder.is_null() {
            log_info!("AIBinder_new failed");
            std::process::exit(1);
        }
        AIBinder_markVintfStability(binder);
        if AServiceManager_addService(binder, name.as_ptr()) != STATUS_OK {
            log_info!("addService failed");
            AIBinder_decStrong(binder);
            std::process::exit(1);
        }
        AIBinder_decStrong(binder);

        log_info!("face bridge ready (v{})", INTERFACE_VERSION);
        if !ABinderProcess_setThreadPoolMaxThreadCount(4) {
            log_info!("setThreadPoolMaxThreadCount failed");
        }
        ABinderProcess_startThreadPool();
        ABinderProcess_joinThreadPool();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    unsafe fn read_i32(parcel: *const AParcel) -> i32 {
        let mut value = 0i32;
        assert_eq!(AParcel_readInt32(parcel, &mut value), STATUS_OK);
        value
    }

    unsafe fn read_byte(parcel: *const AParcel) -> i8 {
        let mut value = 0i8;
        assert_eq!(AParcel_readByte(parcel, &mut value), STATUS_OK);
        value
    }

    unsafe fn read_bool(parcel: *const AParcel) -> bool {
        let mut value = false;
        assert_eq!(AParcel_readBool(parcel, &mut value), STATUS_OK);
        value
    }

    unsafe fn read_float(parcel: *const AParcel) -> f32 {
        let mut value = 0.0f32;
        assert_eq!(AParcel_readFloat(parcel, &mut value), STATUS_OK);
        value
    }

    #[test]
    fn sensor_props_parcel_layout() {
        unsafe {
            let parcel = AParcel_create();
            assert!(!parcel.is_null());
            assert!(write_sensor_props(parcel).is_ok());
            let total = AParcel_getDataPosition(parcel);
            assert_eq!(AParcel_setDataPosition(parcel, 0), STATUS_OK);

            assert_eq!(read_i32(parcel), 1);
            assert_eq!(read_i32(parcel), 1);

            let sensor_start = AParcel_getDataPosition(parcel);
            let sensor_size = read_i32(parcel);

            assert_eq!(read_i32(parcel), 1);
            let common_start = AParcel_getDataPosition(parcel);
            let common_size = read_i32(parcel);
            assert_eq!(read_i32(parcel), 0);
            assert_eq!(read_byte(parcel), 2);
            assert_eq!(read_i32(parcel), 1);
            assert_eq!(read_i32(parcel), 1);
            assert_eq!(read_i32(parcel), 1);
            let component_start = AParcel_getDataPosition(parcel);
            let component_size = read_i32(parcel);
            assert!(component_size >= 4);
            assert_eq!(
                AParcel_setDataPosition(parcel, component_start + component_size),
                STATUS_OK
            );
            assert_eq!(AParcel_getDataPosition(parcel), common_start + common_size);

            assert_eq!(read_byte(parcel), 2);
            assert!(read_bool(parcel));
            assert_eq!(read_i32(parcel), 0);
            assert_eq!(read_i32(parcel), 640);
            assert_eq!(read_i32(parcel), 480);
            assert_eq!(read_float(parcel), 0.0);
            assert_eq!(read_float(parcel), 0.0);
            assert_eq!(read_float(parcel), 1.0);
            assert!(!read_bool(parcel));
            assert_eq!(AParcel_getDataPosition(parcel), sensor_start + sensor_size);
            assert_eq!(sensor_start + sensor_size, total);

            AParcel_delete(parcel);
        }
    }
}
