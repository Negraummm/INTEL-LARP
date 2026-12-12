//! Intel XeSS Super Resolution in place of the title's FidelityFX upscaler:
//! the fourth answer of [`crate::dlss`], loaded dynamically from `libxess.dll`
//! (`LARP_XESS_PATH` or `xess\` beside `larp.exe`).
//!
//! XeSS expects all input textures in `D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE`
//! and the output texture in `D3D12_RESOURCE_STATE_UNORDERED_ACCESS`. Resources whose
//! title state lacks the required bit are transitioned around the dispatch via
//! [`crate::barriers::title_transition`] and restored right after.

use std::ffi::{CStr, c_char, c_void};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock};

use windows::core::Interface;

use crate::ffx::{self, Header};
use crate::object::This;

/// Card zone name used in `LARP_CARD_TIMES`.
pub const CARD_UPSCALING: &str = "layer: XeSS upscaling";

// XeSS result codes (xess.h).
const XESS_RESULT_SUCCESS: i32 = 0;
const XESS_RESULT_WARNING_OLD_DRIVER: i32 = 2;
const XESS_RESULT_ERROR_INVALID_ARGUMENT: i32 = -4;
const XESS_RESULT_ERROR_UNSUPPORTED: i32 = -10;

// XeSS quality settings (xess.h).
const XESS_QUALITY_ULTRA_PERFORMANCE: i32 = 100;
const XESS_QUALITY_PERFORMANCE: i32 = 101;
const XESS_QUALITY_BALANCED: i32 = 102;
const XESS_QUALITY_QUALITY: i32 = 103;
const XESS_QUALITY_ULTRA_QUALITY: i32 = 104;
const XESS_QUALITY_AA: i32 = 106;

// XeSS init flags (xess.h).
const XESS_INIT_FLAG_HIGH_RES_MV: u32 = 1 << 0;
const XESS_INIT_FLAG_INVERTED_DEPTH: u32 = 1 << 1;
const XESS_INIT_FLAG_EXPOSURE_SCALE_TEXTURE: u32 = 1 << 2;
const XESS_INIT_FLAG_RESPONSIVE_PIXEL_MASK: u32 = 1 << 3;
const XESS_INIT_FLAG_LDR_INPUT_COLOR: u32 = 1 << 6;
const XESS_INIT_FLAG_JITTERED_MV: u32 = 1 << 7;
const XESS_INIT_FLAG_ENABLE_AUTOEXPOSURE: u32 = 1 << 8;

// XeSS logging level (xess.h).
const XESS_LOGGING_LEVEL_WARNING: i32 = 2;

// FFX create flags mirrored from dlss.rs / fsr.rs.
const FFX_HDR: u32 = 1 << 0;
const FFX_DISPLAY_RESOLUTION_MV: u32 = 1 << 1;
const FFX_MV_JITTERED: u32 = 1 << 2;
const FFX_DEPTH_INVERTED: u32 = 1 << 3;
const FFX_AUTO_EXPOSURE: u32 = 1 << 5;

const COLOR: usize = 0;
const DEPTH: usize = 1;
const VELOCITY: usize = 2;
const EXPOSURE: usize = 3;
const REACTIVE: usize = 4;
const OUTPUT: usize = 6;
const REQUIRED: [usize; 4] = [COLOR, DEPTH, VELOCITY, OUTPUT];

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct XessVersion {
    major: u16,
    minor: u16,
    patch: u16,
    reserved: u16,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Xess2d {
    x: u32,
    y: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct XessD3D12InitParams {
    output_resolution: Xess2d,
    quality_setting: i32,
    init_flags: u32,
    creation_node_mask: u32,
    visible_node_mask: u32,
    p_temp_buffer_heap: *mut c_void,
    buffer_heap_offset: u64,
    p_temp_texture_heap: *mut c_void,
    texture_heap_offset: u64,
    p_pipeline_library: *mut c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct XessD3D12ExecuteParams {
    p_color_texture: *mut c_void,
    p_velocity_texture: *mut c_void,
    p_depth_texture: *mut c_void,
    p_exposure_scale_texture: *mut c_void,
    p_responsive_pixel_mask_texture: *mut c_void,
    p_output_texture: *mut c_void,
    jitter_offset_x: f32,
    jitter_offset_y: f32,
    exposure_scale: f32,
    reset_history: u32,
    input_width: u32,
    input_height: u32,
    input_color_base: Xess2d,
    input_motion_vector_base: Xess2d,
    input_depth_base: Xess2d,
    input_responsive_mask_base: Xess2d,
    reserved0: Xess2d,
    output_color_base: Xess2d,
    p_descriptor_heap: *mut c_void,
    descriptor_heap_offset: u32,
}

/// Mirror of `ffxDispatchDescUpscale` (matches fsr.rs).
#[repr(C)]
#[derive(Clone, Copy)]
struct DispatchUpscale {
    header: Header,
    command_list: *mut c_void,
    resources: [ffx::Resource; 7],
    jitter: [f32; 2],
    vectors_scale: [f32; 2],
    render: [u32; 2],
    upscale: [u32; 2],
    sharpen: u8,
    sharpness: f32,
    frame_ms: f32,
    pre_exposure: f32,
    reset: u8,
    planes: [f32; 2],
    fov: f32,
    meters: f32,
    flags: u32,
}

const _: () = {
    assert!(std::mem::size_of::<XessVersion>() == 8);
    assert!(std::mem::size_of::<Xess2d>() == 8);
    assert!(std::mem::size_of::<XessD3D12InitParams>() == 0x40);
    assert!(std::mem::offset_of!(XessD3D12InitParams, p_temp_buffer_heap) == 0x18);
    assert!(std::mem::offset_of!(XessD3D12InitParams, p_pipeline_library) == 0x38);
    assert!(std::mem::size_of::<XessD3D12ExecuteParams>() == 0x88);
    assert!(std::mem::offset_of!(XessD3D12ExecuteParams, p_output_texture) == 0x28);
    assert!(std::mem::offset_of!(XessD3D12ExecuteParams, jitter_offset_x) == 0x30);
    assert!(std::mem::offset_of!(XessD3D12ExecuteParams, input_width) == 0x40);
    assert!(std::mem::offset_of!(XessD3D12ExecuteParams, p_descriptor_heap) == 0x78);
    assert!(std::mem::offset_of!(XessD3D12ExecuteParams, descriptor_heap_offset) == 0x80);
    assert!(std::mem::size_of::<DispatchUpscale>() == 0x1B0);
};

type XessHandle = *mut c_void;
type LogCallback = unsafe extern "C" fn(message: *const c_char, level: i32);

type GetVersion = unsafe extern "C" fn(*mut XessVersion) -> i32;
type D3D12CreateContext = unsafe extern "C" fn(*mut c_void, *mut XessHandle) -> i32;
type D3D12Init = unsafe extern "C" fn(XessHandle, *const XessD3D12InitParams) -> i32;
type D3D12Execute = unsafe extern "C" fn(XessHandle, *mut c_void, *const XessD3D12ExecuteParams) -> i32;
type DestroyContext = unsafe extern "C" fn(XessHandle) -> i32;
type SetVelocityScale = unsafe extern "C" fn(XessHandle, f32, f32) -> i32;
type SetJitterScale = unsafe extern "C" fn(XessHandle, f32, f32) -> i32;
type SetLoggingCallback = unsafe extern "C" fn(XessHandle, i32, Option<LogCallback>) -> i32;
type IsOptimalDriver = unsafe extern "C" fn(XessHandle) -> i32;

struct Api {
    create_context: D3D12CreateContext,
    init: D3D12Init,
    execute: D3D12Execute,
    destroy_context: DestroyContext,
    set_velocity_scale: SetVelocityScale,
    set_jitter_scale: SetJitterScale,
    set_logging_callback: Option<SetLoggingCallback>,
    version: String,
}

static API: OnceLock<Api> = OnceLock::new();
static PREPARED: OnceLock<Result<String, String>> = OnceLock::new();

static CREATED: AtomicU64 = AtomicU64::new(0);
static DESTROYED: AtomicU64 = AtomicU64::new(0);
static REFUSED: AtomicU64 = AtomicU64::new(0);
static EVALUATED: AtomicU64 = AtomicU64::new(0);
static FAILED: AtomicU64 = AtomicU64::new(0);
static SKIPPED: AtomicU64 = AtomicU64::new(0);

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn beside_exe(dir_name: &str) -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|e| format!("the executable's folder is not known ({e})"))?;
    let beside = exe.parent().map(|d| d.join(dir_name)).ok_or("the executable has no folder")?;
    Ok(beside.display().to_string())
}

fn library_path() -> Result<String, String> {
    library_path_in(|var| larp_core::config::env_path(var).and_then(|p| p.to_str().map(str::to_owned)))
}

fn library_path_in(named: impl Fn(&str) -> Option<String>) -> Result<String, String> {
    let explicit = named("LARP_XESS_PATH");
    let folder = match &explicit {
        Some(folder) => folder.clone(),
        None => beside_exe("xess")?,
    };
    let trimmed = folder.trim_end_matches(['\\', '/']);
    let dll = if trimmed.to_ascii_lowercase().ends_with("libxess.dll") {
        trimmed.to_owned()
    } else {
        format!(r"{trimmed}\libxess.dll")
    };
    if explicit.is_none() && !std::path::Path::new(&dll).is_file() {
        return Err("LARP_XESS_PATH unset (and no xess\\libxess.dll beside the executable)".to_owned());
    }
    Ok(dll)
}

fn export(module: usize, name: &CStr) -> Result<usize, String> {
    use windows_sys::Win32::System::LibraryLoader::GetProcAddress;
    // SAFETY: loaded DLL handle and null-terminated symbol name.
    match unsafe { GetProcAddress(module as _, name.as_ptr().cast()) } {
        Some(f) => Ok(f as usize),
        None => Err(format!("libxess.dll has no {}", name.to_string_lossy())),
    }
}

fn optional_export(module: usize, name: &CStr) -> Option<usize> {
    export(module, name).ok()
}

unsafe extern "C" fn log_callback(message: *const c_char, level: i32) {
    static SAID: AtomicU64 = AtomicU64::new(0);
    if message.is_null() || SAID.fetch_add(1, Relaxed) >= 50 {
        return;
    }
    // SAFETY: XeSS passes a null-terminated UTF-8 string valid for the callback.
    let text = unsafe { CStr::from_ptr(message) }.to_string_lossy();
    let kind = match level {
        0 => "debug",
        1 => "info",
        2 => "warning",
        _ => "error",
    };
    tracing::warn!(kind, "XeSS runtime: {}", text.trim_end());
}

fn load() -> Result<String, String> {
    use windows_sys::Win32::System::LibraryLoader::{LOAD_WITH_ALTERED_SEARCH_PATH, LoadLibraryExW};
    let host = crate::host::host().ok_or("no host D3D12 device")?;
    let path = library_path()?;
    if !std::path::Path::new(&path).is_file() {
        return Err(format!("no {path}"));
    }
    let w = wide(&path);
    // SAFETY: null-terminated UTF-16 path; module stays loaded for process lifetime.
    let module = unsafe { LoadLibraryExW(w.as_ptr(), std::ptr::null_mut(), LOAD_WITH_ALTERED_SEARCH_PATH) };
    if module.is_null() {
        return Err(format!("{path} could not be loaded"));
    }
    let module = module as usize;
    // SAFETY: function signatures verified against official Intel XeSS SDK headers.
    let api = unsafe {
        let get_version = std::mem::transmute::<usize, GetVersion>(export(module, c"xessGetVersion")?);
        let create_context =
            std::mem::transmute::<usize, D3D12CreateContext>(export(module, c"xessD3D12CreateContext")?);
        let init = std::mem::transmute::<usize, D3D12Init>(export(module, c"xessD3D12Init")?);
        let execute = std::mem::transmute::<usize, D3D12Execute>(export(module, c"xessD3D12Execute")?);
        let destroy_context =
            std::mem::transmute::<usize, DestroyContext>(export(module, c"xessDestroyContext")?);
        let set_velocity_scale =
            std::mem::transmute::<usize, SetVelocityScale>(export(module, c"xessSetVelocityScale")?);
        let set_jitter_scale =
            std::mem::transmute::<usize, SetJitterScale>(export(module, c"xessSetJitterScale")?);
        let set_logging_callback = optional_export(module, c"xessSetLoggingCallback")
            .map(|p| std::mem::transmute::<usize, SetLoggingCallback>(p));
        let is_optimal_driver = optional_export(module, c"xessIsOptimalDriver")
            .map(|p| std::mem::transmute::<usize, IsOptimalDriver>(p));
        let mut ver = XessVersion::default();
        let ver_str = if (get_version)(&mut ver) == XESS_RESULT_SUCCESS {
            format!("{}.{}.{}", ver.major, ver.minor, ver.patch)
        } else {
            "unknown".to_owned()
        };
        // Probe context creation once on the host D3D12 device so unsupported GPUs fail cleanly here.
        let mut probe: XessHandle = std::ptr::null_mut();
        let rc = (create_context)(host.device.as_raw(), &mut probe);
        if rc != XESS_RESULT_SUCCESS || probe.is_null() {
            return Err(format!("xessD3D12CreateContext failed (code {rc}) for {path}"));
        }
        let optimal = is_optimal_driver
            .map(|f| (f)(probe))
            .is_none_or(|r| r == XESS_RESULT_SUCCESS || r == XESS_RESULT_WARNING_OLD_DRIVER);
        let _ = (destroy_context)(probe);
        if !optimal {
            tracing::warn!("XeSS: xessIsOptimalDriver reported a non-optimal driver");
        }
        Api {
            create_context,
            init,
            execute,
            destroy_context,
            set_velocity_scale,
            set_jitter_scale,
            set_logging_callback,
            version: ver_str,
        }
    };
    let line = format!("XeSS {} ({path})", api.version);
    let _ = API.set(api);
    Ok(line)
}

/// Loads `libxess.dll` and validates D3D12 context creation on the host device.
pub fn prepare() -> Result<String, String> {
    PREPARED.get_or_init(load).clone()
}

/// Whether XeSS is loaded and supported on this host device.
pub fn ready() -> bool {
    PREPARED.get().is_some_and(Result::is_ok)
}

/// Loaded XeSS SDK version string, if prepared.
pub fn version() -> Option<String> {
    API.get().map(|a| a.version.clone())
}

/// Maps render/output scale ratio to the closest XeSS quality preset.
fn quality_for_scale(render: [u32; 2], upscale: [u32; 2]) -> i32 {
    if upscale[0] == 0 || render[0] == 0 {
        return XESS_QUALITY_BALANCED;
    }
    let ratio = render[0] as f32 / upscale[0] as f32;
    if ratio >= 0.95 {
        XESS_QUALITY_AA
    } else if ratio >= 0.72 {
        XESS_QUALITY_ULTRA_QUALITY
    } else if ratio >= 0.62 {
        XESS_QUALITY_QUALITY
    } else if ratio >= 0.54 {
        XESS_QUALITY_BALANCED
    } else if ratio >= 0.42 {
        XESS_QUALITY_PERFORMANCE
    } else {
        XESS_QUALITY_ULTRA_PERFORMANCE
    }
}

fn init_flags_for(ctx_flags: u32, has_exposure: bool, has_reactive: bool) -> u32 {
    let mut flags = 0u32;
    if ctx_flags & FFX_HDR == 0 {
        flags |= XESS_INIT_FLAG_LDR_INPUT_COLOR;
    }
    if ctx_flags & FFX_DISPLAY_RESOLUTION_MV != 0 {
        flags |= XESS_INIT_FLAG_HIGH_RES_MV;
    }
    if ctx_flags & FFX_MV_JITTERED != 0 {
        flags |= XESS_INIT_FLAG_JITTERED_MV;
    }
    if ctx_flags & FFX_DEPTH_INVERTED != 0 {
        flags |= XESS_INIT_FLAG_INVERTED_DEPTH;
    }
    if has_exposure && (ctx_flags & FFX_AUTO_EXPOSURE == 0) {
        flags |= XESS_INIT_FLAG_EXPOSURE_SCALE_TEXTURE;
    } else {
        flags |= XESS_INIT_FLAG_ENABLE_AUTOEXPOSURE;
    }
    if has_reactive {
        flags |= XESS_INIT_FLAG_RESPONSIVE_PIXEL_MASK;
    }
    flags
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct InitKey {
    upscale: [u32; 2],
    quality: i32,
    flags: u32,
}

struct Runtime {
    handle: Mutex<XessHandle>,
    key: InitKey,
    use_responsive: bool,
    last_vel_scale: Mutex<[f32; 2]>,
}

// SAFETY: XeSS context handle is accessed exclusively under its Mutex.
unsafe impl Send for Runtime {}
// SAFETY: same as above.
unsafe impl Sync for Runtime {}

impl Drop for Runtime {
    fn drop(&mut self) {
        let Some(api) = API.get() else { return };
        let handle = *self.handle.get_mut().unwrap_or_else(|e| e.into_inner());
        if !handle.is_null() {
            // SAFETY: all command lists referencing this Arc<Runtime> have already retired.
            let rc = unsafe { (api.destroy_context)(handle) };
            if rc != XESS_RESULT_SUCCESS {
                tracing::warn!(result = rc, "XeSS: context could not be destroyed");
            }
            DESTROYED.fetch_add(1, Relaxed);
        }
    }
}

/// Per-title-context XeSS state, lazily initialized on first dispatch.
pub(crate) struct Context {
    runtime: Mutex<Option<Arc<Runtime>>>,
    refused: Mutex<Option<InitKey>>,
}

pub(crate) fn create() -> Context {
    Context { runtime: Mutex::new(None), refused: Mutex::new(None) }
}

fn make_runtime(api: &Api, key: InitKey) -> Option<Arc<Runtime>> {
    let host = crate::host::host()?;
    let mut handle: XessHandle = std::ptr::null_mut();
    // SAFETY: valid D3D12 device pointer and out handle pointer.
    let rc = unsafe { (api.create_context)(host.device.as_raw(), &mut handle) };
    if rc != XESS_RESULT_SUCCESS || handle.is_null() {
        REFUSED.fetch_add(1, Relaxed);
        tracing::error!(result = rc, "XeSS: xessD3D12CreateContext failed");
        return None;
    }
    if let Some(set_log) = api.set_logging_callback {
        // SAFETY: valid handle and static extern "C" callback.
        unsafe {
            let _ = (set_log)(handle, XESS_LOGGING_LEVEL_WARNING, Some(log_callback));
        }
    }
    let try_init = |flags: u32| -> i32 {
        let params = XessD3D12InitParams {
            output_resolution: Xess2d { x: key.upscale[0], y: key.upscale[1] },
            quality_setting: key.quality,
            init_flags: flags,
            creation_node_mask: 0,
            visible_node_mask: 0,
            p_temp_buffer_heap: std::ptr::null_mut(),
            buffer_heap_offset: 0,
            p_temp_texture_heap: std::ptr::null_mut(),
            texture_heap_offset: 0,
            p_pipeline_library: std::ptr::null_mut(),
        };
        // SAFETY: valid handle and initialized C struct.
        unsafe { (api.init)(handle, &params) }
    };
    let mut use_responsive = key.flags & XESS_INIT_FLAG_RESPONSIVE_PIXEL_MASK != 0;
    let mut init_rc = try_init(key.flags);
    if (init_rc == XESS_RESULT_ERROR_INVALID_ARGUMENT || init_rc == XESS_RESULT_ERROR_UNSUPPORTED) && use_responsive {
        tracing::warn!(
            result = init_rc,
            "XeSS: init with responsive mask rejected, retrying without responsive mask"
        );
        use_responsive = false;
        init_rc = try_init(key.flags & !XESS_INIT_FLAG_RESPONSIVE_PIXEL_MASK);
    }
    if init_rc != XESS_RESULT_SUCCESS {
        REFUSED.fetch_add(1, Relaxed);
        tracing::error!(
            result = init_rc,
            output = format_args!("{}x{}", key.upscale[0], key.upscale[1]),
            quality = key.quality,
            flags = format_args!("{:#x}", key.flags),
            "XeSS: xessD3D12Init failed"
        );
        // SAFETY: destroying failed handle immediately before returning.
        unsafe {
            let _ = (api.destroy_context)(handle);
        }
        return None;
    }
    // SAFETY: valid initialized handle.
    unsafe {
        let _ = (api.set_jitter_scale)(handle, 1.0, 1.0);
        let _ = (api.set_velocity_scale)(handle, 1.0, 1.0);
    }
    CREATED.fetch_add(1, Relaxed);
    tracing::info!(
        version = %api.version,
        output = format_args!("{}x{}", key.upscale[0], key.upscale[1]),
        quality = key.quality,
        flags = format_args!("{:#x}", key.flags),
        responsive = use_responsive,
        "XeSS: initialized D3D12 upscaler context"
    );
    Some(Arc::new(Runtime {
        handle: Mutex::new(handle),
        key,
        use_responsive,
        last_vel_scale: Mutex::new([1.0, 1.0]),
    }))
}

fn legacy_state(state: u32) -> u32 {
    const MAP: [(u32, u32); 9] = [
        (ffx::STATE_UNORDERED_ACCESS, 0x8),
        (ffx::STATE_COMPUTE_READ, 0x40),
        (1 << 3, 0x80),
        (1 << 4, 0x800),
        (1 << 5, 0x400),
        (1 << 6, 0x200),
        (1 << 8, 0x4),
        (1 << 9, 0x10),
        (1 << 0, 0),
    ];
    MAP.iter().filter(|(bit, _)| state & bit != 0).fold(0, |s, (_, legacy)| s | legacy)
}

fn once_failed(result: i32) {
    FAILED.fetch_add(1, Relaxed);
    static SAID: AtomicBool = AtomicBool::new(false);
    if !SAID.swap(true, Relaxed) {
        tracing::error!(
            result,
            "upscaler (XeSS): xessD3D12Execute failed; output keeps previous contents (said once; counted)"
        );
    }
}

/// Records an Intel XeSS upscaling pass into the title's command list.
pub(crate) fn dispatch(ctx: &Context, ctx_flags: u32, desc: *const u8, title_list: This) -> u32 {
    let _zone = larp_tracy::zone!("upscaler: XeSS dispatch");
    let Some(api) = API.get() else {
        SKIPPED.fetch_add(1, Relaxed);
        return ffx::ERROR;
    };
    // SAFETY: caller verified DISPATCH_UPSCALE header type.
    let title = unsafe { desc.cast::<DispatchUpscale>().read_unaligned() };
    let mut code = ffx::ERROR;
    let mut ran = false;
    crate::list::with_state(title_list, |list, state| {
        ran = true;
        crate::cardzones::own(list, "layer: upscaler (XeSS)");
        let named = title.resources.map(|r| r.resource as This);
        let active_slots = [COLOR, DEPTH, VELOCITY, EXPOSURE, REACTIVE, OUTPUT];
        let needs = |i: usize| if i == OUTPUT { ffx::STATE_UNORDERED_ACCESS } else { ffx::STATE_COMPUTE_READ };
        let moved: Vec<(usize, u32, u32)> = active_slots
            .into_iter()
            .filter(|&i| !named[i].is_null() && crate::resource::host_side(named[i]).is_some())
            .filter(|&i| title.resources[i].state & needs(i) == 0)
            .map(|i| (i, legacy_state(title.resources[i].state), legacy_state(needs(i))))
            .collect();
        for &(i, from, to) in &moved {
            crate::barriers::title_transition(list, named[i] as usize, u32::MAX, from, to);
        }
        let host: Vec<_> = (0..7)
            .map(|i| match i {
                OUTPUT => crate::dlss::output_resource(list, named[i]),
                _ => crate::dlss::input_resource(list, named[i]),
            })
            .collect();
        let missing: Vec<usize> = REQUIRED.into_iter().filter(|&i| host[i].is_none()).collect();
        let mut exec_rc = None;
        let mut held_runtime = None;
        if missing.is_empty() {
            let has_exposure = host[EXPOSURE].is_some();
            let has_reactive = host[REACTIVE].is_some();
            let key = InitKey {
                upscale: title.upscale,
                quality: quality_for_scale(title.render, title.upscale),
                flags: init_flags_for(ctx_flags, has_exposure, has_reactive),
            };
            let (runtime, old) = {
                let mut slot = ctx.runtime.lock().unwrap_or_else(|e| e.into_inner());
                let mut refused = ctx.refused.lock().unwrap_or_else(|e| e.into_inner());
                if slot.as_ref().is_some_and(|r| r.key == key) {
                    (slot.clone(), None)
                } else if *refused == Some(key) {
                    (None, slot.take())
                } else {
                    let made = make_runtime(api, key);
                    *refused = made.is_none().then_some(key);
                    let old = std::mem::replace(&mut *slot, made.clone());
                    (made, old)
                }
            };
            drop(old);
            if let Some(runtime) = runtime {
                let raw_ptr = |idx: usize| -> *mut c_void {
                    host[idx].as_ref().map_or(std::ptr::null_mut(), |r| r.as_raw())
                };
                let vx = if title.vectors_scale[0] == 0.0 { 1.0 } else { title.vectors_scale[0] };
                let vy = if title.vectors_scale[1] == 0.0 { 1.0 } else { title.vectors_scale[1] };
                let exposure_scale =
                    if title.pre_exposure.is_finite() && title.pre_exposure > 0.0 { title.pre_exposure } else { 1.0 };
                let use_exposure_tex = key.flags & XESS_INIT_FLAG_EXPOSURE_SCALE_TEXTURE != 0;
                let exec = XessD3D12ExecuteParams {
                    p_color_texture: raw_ptr(COLOR),
                    p_velocity_texture: raw_ptr(VELOCITY),
                    p_depth_texture: raw_ptr(DEPTH),
                    p_exposure_scale_texture: if use_exposure_tex {
                        raw_ptr(EXPOSURE)
                    } else {
                        std::ptr::null_mut()
                    },
                    p_responsive_pixel_mask_texture: if runtime.use_responsive {
                        raw_ptr(REACTIVE)
                    } else {
                        std::ptr::null_mut()
                    },
                    p_output_texture: raw_ptr(OUTPUT),
                    jitter_offset_x: title.jitter[0],
                    jitter_offset_y: title.jitter[1],
                    exposure_scale,
                    reset_history: u32::from(title.reset != 0),
                    input_width: title.render[0],
                    input_height: title.render[1],
                    input_color_base: Xess2d::default(),
                    input_motion_vector_base: Xess2d::default(),
                    input_depth_base: Xess2d::default(),
                    input_responsive_mask_base: Xess2d::default(),
                    reserved0: Xess2d::default(),
                    output_color_base: Xess2d::default(),
                    p_descriptor_heap: std::ptr::null_mut(),
                    descriptor_heap_offset: 0,
                };
                crate::cardzones::own(list, CARD_UPSCALING);
                let handle = runtime.handle.lock().unwrap_or_else(|e| e.into_inner());
                {
                    let mut last_vel = runtime.last_vel_scale.lock().unwrap_or_else(|e| e.into_inner());
                    if *last_vel != [vx, vy] {
                        // SAFETY: valid initialized XeSS context handle.
                        unsafe {
                            let _ = (api.set_velocity_scale)(*handle, vx, vy);
                        }
                        *last_vel = [vx, vy];
                    }
                }
                // SAFETY: open command list, live resources, valid XeSS context.
                exec_rc = Some(unsafe { (api.execute)(*handle, list.list.as_raw(), &exec) });
                drop(handle);
                held_runtime = Some(runtime);
            } else {
                SKIPPED.fetch_add(1, Relaxed);
            }
        } else {
            SKIPPED.fetch_add(1, Relaxed);
            static SAID: AtomicBool = AtomicBool::new(false);
            if !SAID.swap(true, Relaxed) {
                tracing::warn!(
                    missing = ?missing,
                    "upscaler (XeSS): dispatch skipped; required resource has no host copy (said once; counted)"
                );
            }
        }
        for &(i, from, to) in &moved {
            crate::barriers::title_transition(list, named[i] as usize, u32::MAX, to, from);
        }
        let Some(rc) = exec_rc else { return };
        state.after_foreign(list);
        if let Some(runtime) = held_runtime {
            list.hold(Box::new(runtime));
        }
        if rc != XESS_RESULT_SUCCESS {
            once_failed(rc);
            crate::cardzones::own(list, crate::cardzones::AFTER_UPSCALER);
            return;
        }
        EVALUATED.fetch_add(1, Relaxed);
        code = ffx::OK;
        if let Some(out) = host[OUTPUT] {
            crate::sharpen::record(list, state, out.as_raw(), ctx_flags & FFX_HDR != 0);
        }
        crate::dlssfg::dispatched(
            list,
            title_list,
            &crate::dlssfg::Dispatched {
                depth: named[DEPTH],
                vectors: named[VELOCITY],
                render: title.render,
                upscale: title.upscale,
                vectors_scale: title.vectors_scale,
                jitter: title.jitter,
                reset: title.reset != 0,
                planes: title.planes,
                fov: title.fov,
                depth_inverted: ctx_flags & FFX_DEPTH_INVERTED != 0,
                vectors_jittered: ctx_flags & FFX_MV_JITTERED != 0,
                vectors_at_output: ctx_flags & FFX_DISPLAY_RESOLUTION_MV != 0,
            },
        );
        crate::cardzones::own(list, crate::cardzones::AFTER_UPSCALER);
    });
    if !ran {
        SKIPPED.fetch_add(1, Relaxed);
    }
    code
}

/// Diagnostics report summary line for XeSS.
#[cfg(feature = "diagnostics")]
pub(crate) fn report(frames: f64) -> String {
    let per = |v: &AtomicU64| v.swap(0, Relaxed) as f64 / frames;
    format!(
        "XeSS {:.2} dispatched, {:.2} failed, {:.2} skipped; since start {} contexts made, {} destroyed, {} refused",
        per(&EVALUATED),
        per(&FAILED),
        per(&SKIPPED),
        CREATED.load(Relaxed),
        DESTROYED.load(Relaxed),
        REFUSED.load(Relaxed),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quality_mapping_covers_all_presets() {
        assert_eq!(quality_for_scale([2560, 1440], [2560, 1440]), XESS_QUALITY_AA);
        assert_eq!(quality_for_scale([1971, 1108], [2560, 1440]), XESS_QUALITY_ULTRA_QUALITY);
        assert_eq!(quality_for_scale([1706, 960], [2560, 1440]), XESS_QUALITY_QUALITY);
        assert_eq!(quality_for_scale([1484, 835], [2560, 1440]), XESS_QUALITY_BALANCED);
        assert_eq!(quality_for_scale([1280, 720], [2560, 1440]), XESS_QUALITY_PERFORMANCE);
        assert_eq!(quality_for_scale([853, 480], [2560, 1440]), XESS_QUALITY_ULTRA_PERFORMANCE);
    }

    #[test]
    fn init_flags_map_hdr_depth_mv_exposure_and_reactive() {
        let f = init_flags_for(FFX_HDR | FFX_DEPTH_INVERTED | FFX_MV_JITTERED, true, true);
        assert_eq!(f & XESS_INIT_FLAG_LDR_INPUT_COLOR, 0);
        assert_ne!(f & XESS_INIT_FLAG_INVERTED_DEPTH, 0);
        assert_ne!(f & XESS_INIT_FLAG_JITTERED_MV, 0);
        assert_ne!(f & XESS_INIT_FLAG_EXPOSURE_SCALE_TEXTURE, 0);
        assert_eq!(f & XESS_INIT_FLAG_ENABLE_AUTOEXPOSURE, 0);
        assert_ne!(f & XESS_INIT_FLAG_RESPONSIVE_PIXEL_MASK, 0);

        let f_auto = init_flags_for(FFX_HDR | FFX_AUTO_EXPOSURE, true, false);
        assert_ne!(f_auto & XESS_INIT_FLAG_ENABLE_AUTOEXPOSURE, 0);
        assert_eq!(f_auto & XESS_INIT_FLAG_EXPOSURE_SCALE_TEXTURE, 0);
        assert_eq!(f_auto & XESS_INIT_FLAG_RESPONSIVE_PIXEL_MASK, 0);
    }

    #[test]
    fn library_path_accepts_folder_or_dll_path() {
        let dir = library_path_in(|v| (v == "LARP_XESS_PATH").then(|| r"Z:\larp\bin\xess\".to_owned()));
        assert_eq!(dir.as_deref(), Ok(r"Z:\larp\bin\xess\libxess.dll"));
        let direct = library_path_in(|v| (v == "LARP_XESS_PATH").then(|| r"Z:\larp\bin\xess\libxess.dll".to_owned()));
        assert_eq!(direct.as_deref(), Ok(r"Z:\larp\bin\xess\libxess.dll"));
    }
}
