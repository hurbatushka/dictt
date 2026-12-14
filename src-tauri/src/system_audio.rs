//! What the computer plays (the other people on a call), as 16 kHz mono chunks.
//! macOS 14.2+: a Core Audio process tap of every app's output. Windows: WASAPI loopback.

pub struct SystemAudio {
    #[cfg(target_os = "macos")]
    _tap: mac::Tap,
    #[cfg(target_os = "windows")]
    _rec: crate::audio::Recorder,
}

impl SystemAudio {
    pub fn start(on_chunk: impl FnMut(Vec<f32>) + Send + 'static) -> Result<SystemAudio, String> {
        #[cfg(target_os = "macos")]
        return Ok(SystemAudio {
            _tap: mac::Tap::start(on_chunk)?,
        });
        #[cfg(target_os = "windows")]
        return Ok(SystemAudio {
            _rec: crate::audio::Recorder::start_speakers(on_chunk)?,
        });
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        {
            let _ = on_chunk;
            Err("Звук системы не поддерживается на этой ОС".into())
        }
    }
}

#[cfg(target_os = "macos")]
mod mac {
    use crate::audio::Resampler;
    use objc2::msg_send;
    use objc2::rc::{Allocated, Retained};
    use objc2::runtime::{AnyClass, AnyObject};
    use objc2_foundation::{NSArray, NSDictionary, NSNumber, NSString, NSUUID};
    use std::ffi::{c_char, c_void};
    use std::sync::Mutex;

    type ObjectId = u32;
    type OsStatus = i32;

    #[repr(C)]
    struct Address {
        selector: u32,
        scope: u32,
        element: u32,
    }

    #[repr(C)]
    #[derive(Default)]
    struct StreamFormat {
        sample_rate: f64,
        format_id: u32,
        format_flags: u32,
        bytes_per_packet: u32,
        frames_per_packet: u32,
        bytes_per_frame: u32,
        channels_per_frame: u32,
        bits_per_channel: u32,
        reserved: u32,
    }

    #[repr(C)]
    struct Buffer {
        channels: u32,
        size: u32,
        data: *mut c_void,
    }

    #[repr(C)]
    struct BufferList {
        count: u32,
        buffers: [Buffer; 1],
    }

    type IoProc = extern "C" fn(
        ObjectId,
        *const c_void,
        *const BufferList,
        *const c_void,
        *mut BufferList,
        *const c_void,
        *mut c_void,
    ) -> OsStatus;

    const fn fourcc(s: &[u8; 4]) -> u32 {
        u32::from_be_bytes(*s)
    }
    const SYSTEM: ObjectId = 1;
    const GLOBAL: u32 = fourcc(b"glob");
    const DEFAULT_OUTPUT: u32 = fourcc(b"dOut");
    const DEVICE_UID: u32 = fourcc(b"uid ");
    const TAP_FORMAT: u32 = fourcc(b"tfmt");
    const LINEAR_PCM: u32 = fourcc(b"lpcm");
    const FLOAT: u32 = 1;
    const NON_INTERLEAVED: u32 = 1 << 5;

    #[link(name = "CoreAudio", kind = "framework")]
    unsafe extern "C" {
        fn AudioHardwareCreateAggregateDevice(desc: *const c_void, out: *mut ObjectId) -> OsStatus;
        fn AudioHardwareDestroyAggregateDevice(id: ObjectId) -> OsStatus;
        fn AudioObjectGetPropertyData(
            id: ObjectId,
            address: *const Address,
            qualifier_size: u32,
            qualifier: *const c_void,
            size: *mut u32,
            data: *mut c_void,
        ) -> OsStatus;
        fn AudioDeviceCreateIOProcID(
            device: ObjectId,
            proc_: IoProc,
            client: *mut c_void,
            out: *mut *mut c_void,
        ) -> OsStatus;
        fn AudioDeviceDestroyIOProcID(device: ObjectId, id: *mut c_void) -> OsStatus;
        fn AudioDeviceStart(device: ObjectId, id: *mut c_void) -> OsStatus;
        fn AudioDeviceStop(device: ObjectId, id: *mut c_void) -> OsStatus;
    }

    unsafe extern "C" {
        fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
    }
    /// RTLD_DEFAULT on macOS
    const ANY_IMAGE: *mut c_void = -2isize as *mut c_void;

    type CreateTap = unsafe extern "C" fn(desc: *mut AnyObject, out: *mut ObjectId) -> OsStatus;
    type DestroyTap = unsafe extern "C" fn(id: ObjectId) -> OsStatus;

    /// The tap functions exist from macOS 14.2: looked up at run time so the app still starts on older systems.
    fn tap_fns() -> Option<(CreateTap, DestroyTap)> {
        unsafe {
            let c = dlsym(ANY_IMAGE, c"AudioHardwareCreateProcessTap".as_ptr());
            let d = dlsym(ANY_IMAGE, c"AudioHardwareDestroyProcessTap".as_ptr());
            if c.is_null() || d.is_null() {
                return None;
            }
            Some((
                std::mem::transmute::<*mut c_void, CreateTap>(c),
                std::mem::transmute::<*mut c_void, DestroyTap>(d),
            ))
        }
    }

    fn check(status: OsStatus, what: &str) -> Result<(), String> {
        if status == 0 {
            Ok(())
        } else {
            Err(format!("Звук системы: {what} ({status})"))
        }
    }

    struct Client {
        resampler: Mutex<Resampler>,
        non_interleaved: bool,
    }

    extern "C" fn on_io(
        _device: ObjectId,
        _now: *const c_void,
        input: *const BufferList,
        _input_time: *const c_void,
        _output: *mut BufferList,
        _output_time: *const c_void,
        client: *mut c_void,
    ) -> OsStatus {
        if input.is_null() || client.is_null() {
            return 0;
        }
        let client = unsafe { &*(client as *const Client) };
        let Ok(mut r) = client.resampler.try_lock() else {
            return 0;
        };
        unsafe {
            let count = (*input).count as usize;
            let buffers = std::slice::from_raw_parts((*input).buffers.as_ptr(), count);
            let channel = |b: &Buffer| -> &[f32] {
                if b.data.is_null() {
                    return &[];
                }
                std::slice::from_raw_parts(b.data as *const f32, b.size as usize / 4)
            };
            if client.non_interleaved && count > 1 {
                // one buffer per channel: average them into mono, then feed as one channel
                let frames = buffers.iter().map(|b| channel(b).len()).min().unwrap_or(0);
                let mono = (0..frames)
                    .map(|i| buffers.iter().map(|b| channel(b)[i]).sum::<f32>() / count as f32);
                r.feed(mono);
            } else if let Some(b) = buffers.first() {
                r.feed(channel(b).iter().copied());
            }
        }
        0
    }

    pub struct Tap {
        tap: ObjectId,
        device: ObjectId,
        proc_id: *mut c_void,
        client: *mut Client,
        destroy_tap: DestroyTap,
    }

    // the raw pointers are only touched on start and in Drop
    unsafe impl Send for Tap {}

    fn default_output_uid() -> Option<Retained<NSString>> {
        unsafe {
            let mut dev: ObjectId = 0;
            let mut size = 4u32;
            let addr = Address {
                selector: DEFAULT_OUTPUT,
                scope: GLOBAL,
                element: 0,
            };
            if AudioObjectGetPropertyData(
                SYSTEM,
                &addr,
                0,
                std::ptr::null(),
                &mut size,
                &mut dev as *mut _ as *mut c_void,
            ) != 0
                || dev == 0
            {
                return None;
            }
            let mut uid: *const c_void = std::ptr::null();
            let mut size = std::mem::size_of::<*const c_void>() as u32;
            let addr = Address {
                selector: DEVICE_UID,
                scope: GLOBAL,
                element: 0,
            };
            if AudioObjectGetPropertyData(
                dev,
                &addr,
                0,
                std::ptr::null(),
                &mut size,
                &mut uid as *mut _ as *mut c_void,
            ) != 0
                || uid.is_null()
            {
                return None;
            }
            // a +1 CFString, toll-free bridged to NSString
            Retained::from_raw(uid as *mut NSString)
        }
    }

    impl Tap {
        pub fn start(on_chunk: impl FnMut(Vec<f32>) + Send + 'static) -> Result<Tap, String> {
            let (create_tap, destroy_tap) =
                tap_fns().ok_or("Запись звука собеседников работает с macOS 14.2")?;
            let class = AnyClass::get(c"CATapDescription")
                .ok_or("Запись звука собеседников работает с macOS 14.2")?;
            unsafe {
                // every app's output, stereo, mixed; private: not visible to other apps
                let none = NSArray::<NSNumber>::new();
                let alloc: Allocated<AnyObject> = msg_send![class, alloc];
                let desc: Option<Retained<AnyObject>> =
                    msg_send![alloc, initStereoGlobalTapButExcludeProcesses: &*none];
                let desc = desc.ok_or("Звук системы: не удалось описать запись")?;
                let _: () = msg_send![&*desc, setPrivate: true];
                let uuid: Retained<NSUUID> = msg_send![&*desc, UUID];
                let tap_uid = uuid.UUIDString();

                let mut tap: ObjectId = 0;
                check(
                    create_tap(Retained::as_ptr(&desc) as *mut AnyObject, &mut tap),
                    "не удалось подключиться",
                )?;
                let tap_guard = scopeguard(tap, destroy_tap);

                let mut fmt = StreamFormat::default();
                let mut size = std::mem::size_of::<StreamFormat>() as u32;
                let addr = Address {
                    selector: TAP_FORMAT,
                    scope: GLOBAL,
                    element: 0,
                };
                check(
                    AudioObjectGetPropertyData(
                        tap,
                        &addr,
                        0,
                        std::ptr::null(),
                        &mut size,
                        &mut fmt as *mut _ as *mut c_void,
                    ),
                    "формат",
                )?;
                if fmt.format_id != LINEAR_PCM
                    || fmt.format_flags & FLOAT == 0
                    || fmt.bits_per_channel != 32
                {
                    return Err(format!(
                        "Звук системы: формат не поддерживается ({} бит)",
                        fmt.bits_per_channel
                    ));
                }
                let non_interleaved = fmt.format_flags & NON_INTERLEAVED != 0;
                let channels = if non_interleaved {
                    1
                } else {
                    fmt.channels_per_frame.max(1) as usize
                };
                log::info!(
                    "system audio tap: {} Hz, {} ch{}",
                    fmt.sample_rate,
                    fmt.channels_per_frame,
                    if non_interleaved { ", planar" } else { "" }
                );

                // the tap is read through a private aggregate device clocked by the output device
                let key = NSString::from_str;
                let sub_tap = NSDictionary::<NSString, AnyObject>::from_retained_objects(
                    &[&*key("uid"), &*key("drift")],
                    &[obj(tap_uid.clone()), obj(NSNumber::new_bool(true))],
                );
                let agg_uid = NSUUID::new().UUIDString();
                let mut keys: Vec<Retained<NSString>> = vec![
                    key("name"),
                    key("uid"),
                    key("private"),
                    key("stacked"),
                    key("tapautostart"),
                    key("taps"),
                ];
                let mut values: Vec<Retained<AnyObject>> = vec![
                    obj(key("dictt meeting")),
                    obj(agg_uid),
                    obj(NSNumber::new_bool(true)),
                    obj(NSNumber::new_bool(false)),
                    obj(NSNumber::new_bool(true)),
                    obj(NSArray::from_retained_slice(&[sub_tap])),
                ];
                if let Some(out) = default_output_uid() {
                    let sub = NSDictionary::<NSString, AnyObject>::from_retained_objects(
                        &[&*key("uid")],
                        &[obj(out.clone())],
                    );
                    keys.push(key("master"));
                    values.push(obj(out));
                    keys.push(key("subdevices"));
                    values.push(obj(NSArray::from_retained_slice(&[sub])));
                }
                let key_refs: Vec<&NSString> = keys.iter().map(|k| &**k).collect();
                let desc_dict =
                    NSDictionary::<NSString, AnyObject>::from_retained_objects(&key_refs, &values);
                let mut device: ObjectId = 0;
                check(
                    AudioHardwareCreateAggregateDevice(
                        Retained::as_ptr(&desc_dict) as *const c_void,
                        &mut device,
                    ),
                    "не удалось создать устройство",
                )?;

                let client = Box::into_raw(Box::new(Client {
                    resampler: Mutex::new(Resampler::new(fmt.sample_rate, channels, on_chunk)),
                    non_interleaved,
                }));
                let mut proc_id: *mut c_void = std::ptr::null_mut();
                let started = check(
                    AudioDeviceCreateIOProcID(device, on_io, client as *mut c_void, &mut proc_id),
                    "обработчик",
                )
                .and_then(|_| {
                    check(
                        AudioDeviceStart(device, proc_id),
                        "не удалось начать запись",
                    )
                });
                if let Err(e) = started {
                    if !proc_id.is_null() {
                        AudioDeviceDestroyIOProcID(device, proc_id);
                    }
                    AudioHardwareDestroyAggregateDevice(device);
                    drop(Box::from_raw(client));
                    return Err(e);
                }
                std::mem::forget(tap_guard);
                Ok(Tap {
                    tap,
                    device,
                    proc_id,
                    client,
                    destroy_tap,
                })
            }
        }
    }

    impl Drop for Tap {
        fn drop(&mut self) {
            unsafe {
                AudioDeviceStop(self.device, self.proc_id);
                AudioDeviceDestroyIOProcID(self.device, self.proc_id);
                AudioHardwareDestroyAggregateDevice(self.device);
                (self.destroy_tap)(self.tap);
                drop(Box::from_raw(self.client));
            }
        }
    }

    /// Destroys the tap if setup fails half way.
    struct TapGuard(ObjectId, DestroyTap);
    impl Drop for TapGuard {
        fn drop(&mut self) {
            unsafe {
                (self.1)(self.0);
            }
        }
    }
    fn scopeguard(tap: ObjectId, destroy: DestroyTap) -> TapGuard {
        TapGuard(tap, destroy)
    }

    fn obj<T: objc2::Message>(x: Retained<T>) -> Retained<AnyObject> {
        // every Objective-C object is an AnyObject
        unsafe { Retained::cast_unchecked(x) }
    }
}
