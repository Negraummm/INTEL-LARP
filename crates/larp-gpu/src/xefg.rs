//! Intel XeSS Frame Generation (XeFG) + Xe Low Latency (XeLL) swap chain backend.
//! Loaded dynamically from `libxess_fg.dll` (and optional `libxell.dll`) in
//! `LARP_XESS_PATH` or `xess\` beside `larp.exe`.
//!
//! XeFG wraps the D3D12 DXGI swap chain via `xefgSwapChainD3D12InitFromSwapChainDesc`
//! and generates interpolated frames inside `IDXGISwapChain::Present` after each frame's
//! camera constants, depth, and motion vectors are tagged. When disabled or when another
//! frame generator (FSR/MVFG) is selected in the F10 menu, `xefgSwapChainSetEnabled(0)`
//! turns the proxy into a clean pass-through.

use std::ffi::{CStr, c_char, c_void};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::*};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct3D12::{ID3D12CommandQueue, ID3D12Device};
use windows::Win32::Graphics::Dxgi::{DXGI_SWAP_CHAIN_DESC1, IDXGIFactory2, IDXGISwapChain3};
use windows::core::{GUID, Interface};

// XeFG result codes (xefg_swapchain.h).
const XEFG_RESULT_SUCCESS: i32 = 0;

// XeFG init flags (xefg_swapchain.h).
const XEFG_INIT_FLAG_INVERTED_DEPTH: u32 = 1 << 0;

// XeFG resource types (xefg_swapchain.h).
const XEFG_RES_DEPTH: u32 = 1;
const XEFG_RES_MOTION_VECTOR: u32 = 2;

// XeFG resource validity (xefg_swapchain.h).
const XEFG_RV_UNTIL_NEXT_PRESENT: u32 = 0;

// XeFG UI mode (xefg_swapchain.h).
const XEFG_UI_MODE_NONE: u32 = 1;

// XeFG logging level (xefg_swapchain.h).
const XEFG_LOGGING_WARNING: i32 = 2;

const XEFG_USE_MAX_INTERPOLATED: u32 = u32::MAX;

// D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE (rest state of dlssfg copies).
const INPUT_STATE: u32 = 0x40;

// XeLL markers (xell.h).
const XELL_PRESENT_START: u32 = 4;
const XELL_PRESENT_END: u32 = 5;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct XefgVersion {
    major: u16,
    minor: u16,
    patch: u16,
    reserved: u16,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Xefg2d {
    x: u32,
    y: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct XefgProperties {
    required_descriptor_count: u32,
    temp_buffer_heap_size: u64,
    temp_texture_heap_size: u64,
    constant_buffer_size: u64,
    max_supported_interpolations: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct XefgInitParams {
    p_application_swap_chain: *mut c_void,
    init_flags: u32,
    max_interpolated_frames: u32,
    creation_node_mask: u32,
    visible_node_mask: u32,
    p_temp_buffer_heap: *mut c_void,
    buffer_heap_offset: u64,
    p_temp_texture_heap: *mut c_void,
    texture_heap_offset: u64,
    p_pipeline_library: *mut c_void,
    ui_mode: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct XefgResourceData {
    kind: u32,
    validity: u32,
    resource_base: Xefg2d,
    resource_size: Xefg2d,
    p_resource: *mut c_void,
    incoming_state: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct XefgFrameConstants {
    view_matrix: [f32; 16],
    projection_matrix: [f32; 16],
    jitter_offset_x: f32,
    jitter_offset_y: f32,
    motion_vector_scale_x: f32,
    motion_vector_scale_y: f32,
    reset_history: u32,
    frame_render_time: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct XefgPresentStatus {
    frames_presented: u32,
    frame_gen_result: i32,
    is_frame_gen_enabled: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct XellSleepParams {
    minimum_interval_us: u32,
    flags: u32,
}

const _: () = {
    assert!(std::mem::size_of::<XefgVersion>() == 8);
    assert!(std::mem::size_of::<Xefg2d>() == 8);
    assert!(std::mem::size_of::<XefgProperties>() == 0x28);
    assert!(std::mem::offset_of!(XefgProperties, max_supported_interpolations) == 0x20);
    assert!(std::mem::size_of::<XefgInitParams>() == 0x48);
    assert!(std::mem::offset_of!(XefgInitParams, p_pipeline_library) == 0x38);
    assert!(std::mem::offset_of!(XefgInitParams, ui_mode) == 0x40);
    assert!(std::mem::size_of::<XefgResourceData>() == 0x28);
    assert!(std::mem::offset_of!(XefgResourceData, p_resource) == 0x18);
    assert!(std::mem::offset_of!(XefgResourceData, incoming_state) == 0x20);
    assert!(std::mem::size_of::<XefgFrameConstants>() == 0x98);
    assert!(std::mem::offset_of!(XefgFrameConstants, projection_matrix) == 0x40);
    assert!(std::mem::offset_of!(XefgFrameConstants, jitter_offset_x) == 0x80);
    assert!(std::mem::offset_of!(XefgFrameConstants, reset_history) == 0x90);
    assert!(std::mem::size_of::<XefgPresentStatus>() == 12);
    assert!(std::mem::size_of::<XellSleepParams>() == 8);
};

type XefgHandle = *mut c_void;
type XellHandle = *mut c_void;
type LogCallback = unsafe extern "C" fn(message: *const c_char, level: i32, user_data: *mut c_void);

type GetVersion = unsafe extern "C" fn(*mut XefgVersion) -> i32;
type CreateContext = unsafe extern "C" fn(*mut c_void, *mut XefgHandle) -> i32;
type GetProperties = unsafe extern "C" fn(XefgHandle, *mut XefgProperties) -> i32;
type InitFromDesc = unsafe extern "C" fn(
    XefgHandle,
    *mut c_void,
    *const c_void,
    *const c_void,
    *mut c_void,
    *mut c_void,
    *const XefgInitParams,
) -> i32;
type GetSwapChainPtr = unsafe extern "C" fn(XefgHandle, *const GUID, *mut *mut c_void) -> i32;
type TagFrameResource = unsafe extern "C" fn(XefgHandle, *mut c_void, u32, *const XefgResourceData) -> i32;
type TagFrameConstants = unsafe extern "C" fn(XefgHandle, u32, *const XefgFrameConstants) -> i32;
type SetEnabled = unsafe extern "C" fn(XefgHandle, u32) -> i32;
type SetPresentId = unsafe extern "C" fn(XefgHandle, u32) -> i32;
type GetLastPresentStatus = unsafe extern "C" fn(XefgHandle, *mut XefgPresentStatus) -> i32;
type SetLoggingCallback = unsafe extern "C" fn(XefgHandle, i32, Option<LogCallback>, *mut c_void) -> i32;
type SetLatencyReduction = unsafe extern "C" fn(XefgHandle, *mut c_void) -> i32;
type SetNumInterpolatedFrames = unsafe extern "C" fn(XefgHandle, u32) -> i32;
type Destroy = unsafe extern "C" fn(XefgHandle) -> i32;

type XellCreateContext = unsafe extern "C" fn(*mut c_void, *mut XellHandle) -> i32;
type XellDestroyContext = unsafe extern "C" fn(XellHandle) -> i32;
type XellSetSleepMode = unsafe extern "C" fn(XellHandle, *const XellSleepParams) -> i32;
type XellAddMarkerData = unsafe extern "C" fn(XellHandle, u32, u32) -> i32;

struct XellApi {
    create_context: XellCreateContext,
    destroy_context: XellDestroyContext,
    set_sleep_mode: Option<XellSetSleepMode>,
    add_marker_data: Option<XellAddMarkerData>,
}

struct Api {
    create_context: CreateContext,
    get_properties: GetProperties,
    init_from_desc: InitFromDesc,
    get_swap_chain_ptr: GetSwapChainPtr,
    tag_resource: TagFrameResource,
    tag_constants: TagFrameConstants,
    set_enabled: SetEnabled,
    set_present_id: SetPresentId,
    get_last_status: Option<GetLastPresentStatus>,
    set_logging_callback: Option<SetLoggingCallback>,
    set_latency_reduction: Option<SetLatencyReduction>,
    set_num_interpolated: Option<SetNumInterpolatedFrames>,
    destroy: Destroy,
    xell: Option<XellApi>,
    version: String,
    max_interpolated: u32,
}

struct LiveState {
    handle: XefgHandle,
    xell: XellHandle,
    enabled: bool,
    interp: u32,
    max_interp: u32,
    previous_sizes: Option<[[u32; 2]; 3]>,
    last_present_time: Option<Instant>,
    last_present_id: u32,
    kept: Vec<Box<dyn std::any::Any + Send>>,
}

// SAFETY: XeFG/XeLL handles are accessed only under the STATE Mutex on the presenting thread.
unsafe impl Send for LiveState {}

static API: OnceLock<Api> = OnceLock::new();
static PREPARED: OnceLock<Result<u32, String>> = OnceLock::new();
static LIVE: AtomicBool = AtomicBool::new(false);
static SWAP_CHAIN_FAILED: AtomicBool = AtomicBool::new(false);
static FG_PER: AtomicU32 = AtomicU32::new(1);
static NEXT_PRESENT_ID: AtomicU32 = AtomicU32::new(1);
static TAGGED: AtomicU64 = AtomicU64::new(0);
static STATE: Mutex<Option<LiveState>> = Mutex::new(None);

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn export(module: usize, name: &CStr) -> Result<usize, String> {
    use windows_sys::Win32::System::LibraryLoader::GetProcAddress;
    // SAFETY: loaded DLL handle and null-terminated export name.
    match unsafe { GetProcAddress(module as _, name.as_ptr().cast()) } {
        Some(f) => Ok(f as usize),
        None => Err(format!("libxess_fg.dll has no {}", name.to_string_lossy())),
    }
}

fn optional_export(module: usize, name: &CStr) -> Option<usize> {
    export(module, name).ok()
}

unsafe extern "C" fn log_callback(message: *const c_char, level: i32, _user_data: *mut c_void) {
    static SAID: AtomicU64 = AtomicU64::new(0);
    if message.is_null() || SAID.fetch_add(1, Relaxed) >= 50 {
        return;
    }
    // SAFETY: XeFG passes a null-terminated UTF-8 string valid for the callback.
    let text = unsafe { CStr::from_ptr(message) }.to_string_lossy();
    let kind = match level {
        0 => "debug",
        1 => "info",
        2 => "warning",
        _ => "error",
    };
    tracing::warn!(kind, "XeFG runtime: {}", text.trim_end());
}

fn xess_folder() -> Result<String, String> {
    if let Some(p) = larp_core::config::env_path("LARP_XESS_PATH").and_then(|p| p.to_str().map(str::to_owned)) {
        let trimmed = p.trim_end_matches(['\\', '/']);
        if trimmed.to_ascii_lowercase().ends_with(".dll") {
            if let Some(parent) = std::path::Path::new(trimmed).parent() {
                return Ok(parent.display().to_string());
            }
        }
        return Ok(trimmed.to_owned());
    }
    let exe = std::env::current_exe().map_err(|e| format!("the executable's folder is not known ({e})"))?;
    let beside = exe.parent().map(|d| d.join("xess")).ok_or("the executable has no folder")?;
    Ok(beside.display().to_string())
}

fn load_xell(folder: &str) -> Option<XellApi> {
    use windows_sys::Win32::System::LibraryLoader::{LOAD_WITH_ALTERED_SEARCH_PATH, LoadLibraryExW};
    let path = format!(r"{folder}\libxell.dll");
    if !std::path::Path::new(&path).is_file() {
        return None;
    }
    let w = wide(&path);
    // SAFETY: null-terminated path; stays loaded for process lifetime.
    let module = unsafe { LoadLibraryExW(w.as_ptr(), std::ptr::null_mut(), LOAD_WITH_ALTERED_SEARCH_PATH) };
    if module.is_null() {
        return None;
    }
    let m = module as usize;
    let create_context = optional_export(m, c"xellD3D12CreateContext")?;
    let destroy_context = optional_export(m, c"xellDestroyContext")?;
    // SAFETY: verified against official xell.h / xell_d3d12.h.
    unsafe {
        Some(XellApi {
            create_context: std::mem::transmute::<usize, XellCreateContext>(create_context),
            destroy_context: std::mem::transmute::<usize, XellDestroyContext>(destroy_context),
            set_sleep_mode: optional_export(m, c"xellSetSleepMode")
                .map(|p| std::mem::transmute::<usize, XellSetSleepMode>(p)),
            add_marker_data: optional_export(m, c"xellAddMarkerData")
                .map(|p| std::mem::transmute::<usize, XellAddMarkerData>(p)),
        })
    }
}

fn load() -> Result<u32, String> {
    use windows_sys::Win32::System::LibraryLoader::{LOAD_WITH_ALTERED_SEARCH_PATH, LoadLibraryExW};
    let host = crate::host::host().ok_or("no host D3D12 device")?;
    let folder = xess_folder()?;
    let path = format!(r"{folder}\libxess_fg.dll");
    if !std::path::Path::new(&path).is_file() {
        return Err(format!("no {path}"));
    }
    let xell = load_xell(&folder);
    let w = wide(&path);
    // SAFETY: null-terminated UTF-16 path; altered search path resolves libxell.dll beside it.
    let module = unsafe { LoadLibraryExW(w.as_ptr(), std::ptr::null_mut(), LOAD_WITH_ALTERED_SEARCH_PATH) };
    if module.is_null() {
        return Err(format!("{path} could not be loaded"));
    }
    let m = module as usize;
    // SAFETY: signatures verified against official xefg_swapchain.h and xefg_swapchain_d3d12.h.
    let api = unsafe {
        let get_version = std::mem::transmute::<usize, GetVersion>(export(m, c"xefgSwapChainGetVersion")?);
        let create_context =
            std::mem::transmute::<usize, CreateContext>(export(m, c"xefgSwapChainD3D12CreateContext")?);
        let get_properties =
            std::mem::transmute::<usize, GetProperties>(export(m, c"xefgSwapChainGetProperties")?);
        let init_from_desc =
            std::mem::transmute::<usize, InitFromDesc>(export(m, c"xefgSwapChainD3D12InitFromSwapChainDesc")?);
        let get_swap_chain_ptr =
            std::mem::transmute::<usize, GetSwapChainPtr>(export(m, c"xefgSwapChainD3D12GetSwapChainPtr")?);
        let tag_resource =
            std::mem::transmute::<usize, TagFrameResource>(export(m, c"xefgSwapChainD3D12TagFrameResource")?);
        let tag_constants =
            std::mem::transmute::<usize, TagFrameConstants>(export(m, c"xefgSwapChainTagFrameConstants")?);
        let set_enabled = std::mem::transmute::<usize, SetEnabled>(export(m, c"xefgSwapChainSetEnabled")?);
        let set_present_id =
            std::mem::transmute::<usize, SetPresentId>(export(m, c"xefgSwapChainSetPresentId")?);
        let get_last_status = optional_export(m, c"xefgSwapChainGetLastPresentStatus")
            .map(|p| std::mem::transmute::<usize, GetLastPresentStatus>(p));
        let set_logging_callback = optional_export(m, c"xefgSwapChainSetLoggingCallback")
            .map(|p| std::mem::transmute::<usize, SetLoggingCallback>(p));
        let set_latency_reduction = optional_export(m, c"xefgSwapChainSetLatencyReduction")
            .map(|p| std::mem::transmute::<usize, SetLatencyReduction>(p));
        let set_num_interpolated = optional_export(m, c"xefgSwapChainSetNumInterpolatedFrames")
            .map(|p| std::mem::transmute::<usize, SetNumInterpolatedFrames>(p));
        let destroy = std::mem::transmute::<usize, Destroy>(export(m, c"xefgSwapChainDestroy")?);

        let mut ver = XefgVersion::default();
        let ver_str = if (get_version)(&mut ver) == XEFG_RESULT_SUCCESS {
            format!("{}.{}.{}", ver.major, ver.minor, ver.patch)
        } else {
            "unknown".to_owned()
        };

        let mut probe: XefgHandle = std::ptr::null_mut();
        let rc = (create_context)(host.device.as_raw(), &mut probe);
        if rc != XEFG_RESULT_SUCCESS || probe.is_null() {
            return Err(format!("xefgSwapChainD3D12CreateContext failed (code {rc}) for {path}"));
        }
        let mut props = XefgProperties::default();
        let _ = (get_properties)(probe, &mut props);
        let _ = (destroy)(probe);
        let max_interpolated = props.max_supported_interpolations.clamp(1, 5);
        tracing::info!(
            version = %ver_str,
            max_interpolated,
            xell = xell.is_some(),
            path = %path,
            "XeFG: frame generation runtime ready"
        );
        Api {
            create_context,
            get_properties,
            init_from_desc,
            get_swap_chain_ptr,
            tag_resource,
            tag_constants,
            set_enabled,
            set_present_id,
            get_last_status,
            set_logging_callback,
            set_latency_reduction,
            set_num_interpolated,
            destroy,
            xell,
            version: ver_str,
            max_interpolated,
        }
    };
    let max_interpolated = api.max_interpolated;
    let _ = API.set(api);
    Ok(max_interpolated)
}

/// Probes `libxess_fg.dll` and returns max supported interpolated frames (1..=5).
pub(crate) fn prepare() -> Result<u32, String> {
    PREPARED.get_or_init(load).clone()
}

/// Whether XeFG runtime loaded and passed device probe.
pub(crate) fn ready() -> bool {
    PREPARED.get().is_some_and(Result::is_ok) && !SWAP_CHAIN_FAILED.load(Relaxed)
}

/// Loaded XeFG version string.
pub(crate) fn version() -> Option<String> {
    API.get().map(|a| a.version.clone())
}

/// Whether the host swap chain is wrapped by XeFG.
pub(crate) fn live() -> bool {
    LIVE.load(Acquire)
}

/// Whether XeFG should wrap the swap chain at creation time.
pub(crate) fn wants_swap_chain() -> bool {
    if std::env::var("LARP_XEFG_SWAPCHAIN").ok().as_deref().map(str::trim) == Some("0") {
        return false;
    }
    if crate::slfg::ready() || crate::slfg::live() {
        return false;
    }
    // Prepare lazily if presenter runs before dlssfg::prepare.
    if PREPARED.get().is_none() && (crate::host::is_intel_vendor() || crate::dlssfg::asked_xefg()) {
        let _ = prepare();
    }
    ready() && (crate::dlssfg::asked_xefg() || crate::host::is_intel_vendor())
}

/// Whether XeFG is actively driving frame generation on the current present.
pub(crate) fn active_for_present() -> bool {
    live() && crate::dlssfg::chosen_is_xefg() && crate::dlssfg::asked_count() != 0
}

/// Frames shown per title frame during last present (1 when inactive/off).
pub(crate) fn shown_per_frame() -> u32 {
    FG_PER.load(Relaxed)
}

/// Wraps swap chain creation through XeFG so XeFG can generate frames on Present().
pub(crate) fn create_swap_chain(
    device: &ID3D12Device,
    queue: &ID3D12CommandQueue,
    factory: &IDXGIFactory2,
    hwnd: HWND,
    desc: &DXGI_SWAP_CHAIN_DESC1,
) -> Option<IDXGISwapChain3> {
    if !wants_swap_chain() {
        return None;
    }
    let api = API.get()?;
    // SAFETY: valid device, queue, factory, hwnd, and DXGI_SWAP_CHAIN_DESC1.
    unsafe {
        // Release any previous swap chain context on window recreation.
        if let Some(old) = STATE.lock().unwrap_or_else(|e| e.into_inner()).take() {
            LIVE.store(false, Release);
            let _ = (api.destroy)(old.handle);
            if !old.xell.is_null() {
                if let Some(xell) = &api.xell {
                    let _ = (xell.destroy_context)(old.xell);
                }
            }
        }
        let mut handle: XefgHandle = std::ptr::null_mut();
        let rc = (api.create_context)(device.as_raw(), &mut handle);
        if rc != XEFG_RESULT_SUCCESS || handle.is_null() {
            tracing::warn!(result = rc, "XeFG: create_context failed during swap chain setup");
            SWAP_CHAIN_FAILED.store(true, Relaxed);
            crate::dlssfg::give_up_xefg(&format!("xefgSwapChainD3D12CreateContext failed ({rc})"));
            return None;
        }
        if let Some(set_log) = api.set_logging_callback {
            let _ = (set_log)(handle, XEFG_LOGGING_WARNING, Some(log_callback), std::ptr::null_mut());
        }
        let mut xell_ctx: XellHandle = std::ptr::null_mut();
        if let (Some(xell), Some(set_lr)) = (&api.xell, api.set_latency_reduction) {
            let xrc = (xell.create_context)(device.as_raw(), &mut xell_ctx);
            if xrc == 0 && !xell_ctx.is_null() {
                if let Some(set_sleep) = xell.set_sleep_mode {
                    let params = XellSleepParams { minimum_interval_us: 0, flags: 1 };
                    let _ = (set_sleep)(xell_ctx, &params);
                }
                let lrc = (set_lr)(handle, xell_ctx);
                if lrc != XEFG_RESULT_SUCCESS {
                    tracing::warn!(result = lrc, "XeFG: SetLatencyReduction returned non-zero; continuing without XeLL");
                    let _ = (xell.destroy_context)(xell_ctx);
                    xell_ctx = std::ptr::null_mut();
                }
            } else {
                xell_ctx = std::ptr::null_mut();
            }
        }
        let init_params = XefgInitParams {
            p_application_swap_chain: std::ptr::null_mut(),
            init_flags: XEFG_INIT_FLAG_INVERTED_DEPTH,
            max_interpolated_frames: XEFG_USE_MAX_INTERPOLATED,
            creation_node_mask: 0,
            visible_node_mask: 0,
            p_temp_buffer_heap: std::ptr::null_mut(),
            buffer_heap_offset: 0,
            p_temp_texture_heap: std::ptr::null_mut(),
            texture_heap_offset: 0,
            p_pipeline_library: std::ptr::null_mut(),
            ui_mode: XEFG_UI_MODE_NONE,
        };
        let irc = (api.init_from_desc)(
            handle,
            hwnd.0,
            std::ptr::from_ref(desc).cast(),
            std::ptr::null(),
            queue.as_raw(),
            factory.as_raw(),
            &init_params,
        );
        if irc != XEFG_RESULT_SUCCESS {
            tracing::warn!(result = irc, "XeFG: InitFromSwapChainDesc failed; falling back to plain swap chain");
            let _ = (api.destroy)(handle);
            if !xell_ctx.is_null() {
                if let Some(xell) = &api.xell {
                    let _ = (xell.destroy_context)(xell_ctx);
                }
            }
            SWAP_CHAIN_FAILED.store(true, Relaxed);
            crate::dlssfg::give_up_xefg(&format!("xefgSwapChainD3D12InitFromSwapChainDesc failed ({irc})"));
            return None;
        }
        let mut raw_sc: *mut c_void = std::ptr::null_mut();
        let grc = (api.get_swap_chain_ptr)(handle, &IDXGISwapChain3::IID, &mut raw_sc);
        if grc != XEFG_RESULT_SUCCESS || raw_sc.is_null() {
            tracing::warn!(result = grc, "XeFG: GetSwapChainPtr failed; falling back to plain swap chain");
            let _ = (api.destroy)(handle);
            if !xell_ctx.is_null() {
                if let Some(xell) = &api.xell {
                    let _ = (xell.destroy_context)(xell_ctx);
                }
            }
            SWAP_CHAIN_FAILED.store(true, Relaxed);
            crate::dlssfg::give_up_xefg(&format!("xefgSwapChainD3D12GetSwapChainPtr failed ({grc})"));
            return None;
        }
        let _ = (api.set_enabled)(handle, 0);
        let mut props = XefgProperties::default();
        let _ = (api.get_properties)(handle, &mut props);
        let max_interp = props.max_supported_interpolations.clamp(1, api.max_interpolated);
        let swap_chain = IDXGISwapChain3::from_raw(raw_sc);
        *STATE.lock().unwrap_or_else(|e| e.into_inner()) = Some(LiveState {
            handle,
            xell: xell_ctx,
            enabled: false,
            interp: 1,
            max_interp,
            previous_sizes: None,
            last_present_time: None,
            last_present_id: 0,
            kept: Vec::new(),
        });
        LIVE.store(true, Release);
        tracing::info!(
            version = %api.version,
            max_interp,
            xell = !xell_ctx.is_null(),
            "XeFG: proxy swap chain initialized"
        );
        Some(swap_chain)
    }
}

/// Tags frame resources/constants and toggles XeFG right before IDXGISwapChain::Present.
pub(crate) fn before_present(size: [u32; 2]) {
    if !live() {
        return;
    }
    let Some(api) = API.get() else { return };
    let mut guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let Some(state) = guard.as_mut() else { return };
    let wanted = if crate::dlssfg::chosen_is_xefg() {
        crate::dlssfg::asked_count()
    } else {
        0
    };
    if wanted == 0 {
        if state.enabled {
            // SAFETY: valid XeFG context handle on presenting thread.
            unsafe {
                let _ = (api.set_enabled)(state.handle, 0);
            }
            state.enabled = false;
            FG_PER.store(1, Relaxed);
        }
        state.last_present_id = 0;
        return;
    }
    let inputs = crate::dlssfg::for_streamline(true);
    let previous_sizes = state.previous_sizes.take();
    let Some(f) = inputs else {
        if state.enabled {
            // SAFETY: disable interpolation on menus/loading screens with no upscaler inputs.
            unsafe {
                let _ = (api.set_enabled)(state.handle, 0);
            }
            state.enabled = false;
            FG_PER.store(1, Relaxed);
        }
        state.last_present_id = 0;
        return;
    };
    let sizes = [f.render, f.vectors_size, size];
    let present_id = NEXT_PRESENT_ID.fetch_add(1, Relaxed).max(1);
    let now = Instant::now();
    let frame_ms = state
        .last_present_time
        .replace(now)
        .map_or(16.6667, |prev| (prev.elapsed().as_secs_f32() * 1000.0).clamp(1.0, 200.0));
    let (view_matrix, projection_matrix) = f.xefg_matrices();
    let scale = |v: f32| if v == 0.0 { 1.0 } else { v };
    let constants = XefgFrameConstants {
        view_matrix,
        projection_matrix,
        jitter_offset_x: f.jitter[0],
        jitter_offset_y: f.jitter[1],
        motion_vector_scale_x: scale(f.vectors_scale[0]),
        motion_vector_scale_y: scale(f.vectors_scale[1]),
        reset_history: u32::from(f.reset || previous_sizes != Some(sizes)),
        frame_render_time: frame_ms,
    };
    let depth_res = XefgResourceData {
        kind: XEFG_RES_DEPTH,
        validity: XEFG_RV_UNTIL_NEXT_PRESENT,
        resource_base: Xefg2d::default(),
        resource_size: Xefg2d { x: f.render[0], y: f.render[1] },
        p_resource: f.depth.as_raw(),
        incoming_state: INPUT_STATE,
    };
    let mv_res = XefgResourceData {
        kind: XEFG_RES_MOTION_VECTOR,
        validity: XEFG_RV_UNTIL_NEXT_PRESENT,
        resource_base: Xefg2d::default(),
        resource_size: Xefg2d { x: f.vectors_size[0], y: f.vectors_size[1] },
        p_resource: f.vectors.as_raw(),
        incoming_state: INPUT_STATE,
    };
    let target_interp = wanted.min(state.max_interp).max(1);
    // SAFETY: valid XeFG context, live D3D12 resources in INPUT_STATE, presenting thread.
    unsafe {
        if let Some(set_num) = api.set_num_interpolated {
            if target_interp != state.interp {
                if (set_num)(state.handle, target_interp) == XEFG_RESULT_SUCCESS {
                    state.interp = target_interp;
                }
            }
        }
        let c_rc = (api.tag_constants)(state.handle, present_id, &constants);
        let d_rc = (api.tag_resource)(state.handle, std::ptr::null_mut(), present_id, &depth_res);
        let m_rc = (api.tag_resource)(state.handle, std::ptr::null_mut(), present_id, &mv_res);
        if c_rc == XEFG_RESULT_SUCCESS && d_rc == XEFG_RESULT_SUCCESS && m_rc == XEFG_RESULT_SUCCESS {
            if !state.enabled {
                let erc = (api.set_enabled)(state.handle, 1);
                state.enabled = erc == XEFG_RESULT_SUCCESS;
                tracing::info!(
                    enabled = state.enabled,
                    times = state.interp + 1,
                    result = erc,
                    "XeFG: frame generation switched"
                );
            }
            let _ = (api.set_present_id)(state.handle, present_id);
            if !state.xell.is_null() {
                if let Some(add_marker) = api.xell.as_ref().and_then(|x| x.add_marker_data) {
                    let _ = (add_marker)(state.xell, present_id, XELL_PRESENT_START);
                }
            }
            state.previous_sizes = Some(sizes);
            state.last_present_id = present_id;
            TAGGED.fetch_add(1, Relaxed);
        } else {
            static SAID: AtomicBool = AtomicBool::new(false);
            if !SAID.swap(true, Relaxed) {
                tracing::warn!(c_rc, d_rc, m_rc, "XeFG: failed to tag frame inputs (said once)");
            }
            if state.enabled {
                let _ = (api.set_enabled)(state.handle, 0);
                state.enabled = false;
                FG_PER.store(1, Relaxed);
            }
            state.last_present_id = 0;
        }
    }
    state.kept.push(f.keep);
    if state.kept.len() > 4 {
        state.kept.remove(0);
    }
}

/// Reads last present interpolation status and records XeLL present-end marker.
pub(crate) fn after_present() {
    if !live() {
        return;
    }
    let Some(api) = API.get() else { return };
    let guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let Some(state) = guard.as_ref() else { return };
    if state.last_present_id != 0 && !state.xell.is_null() {
        if let Some(add_marker) = api.xell.as_ref().and_then(|x| x.add_marker_data) {
            // SAFETY: valid XeLL context and matching present id.
            unsafe {
                let _ = (add_marker)(state.xell, state.last_present_id, XELL_PRESENT_END);
            }
        }
    }
    if !state.enabled {
        return;
    }
    if let Some(get_status) = api.get_last_status {
        let mut status = XefgPresentStatus::default();
        // SAFETY: valid XeFG context and writable output struct.
        if unsafe { (get_status)(state.handle, &mut status) } == XEFG_RESULT_SUCCESS {
            let shown = status.frames_presented.max(1);
            FG_PER.store(shown, Relaxed);
            if shown > 1 {
                crate::dlssfg::note_xefg_generated(u64::from(shown - 1));
            }
        }
    }
}

/// Temporarily disables XeFG before ResizeBuffers so DXGI resize succeeds cleanly.
pub(crate) fn resizing() {
    if !live() {
        return;
    }
    let Some(api) = API.get() else { return };
    let mut guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let Some(state) = guard.as_mut() else { return };
    if state.enabled {
        // SAFETY: valid XeFG context on presenting thread.
        unsafe {
            let _ = (api.set_enabled)(state.handle, 0);
        }
        state.enabled = false;
        FG_PER.store(1, Relaxed);
    }
    state.previous_sizes = None;
}

/// Status string for F10 menu when XeFG is the selected generator.
pub(crate) fn status(asked: u32) -> Option<String> {
    if !crate::dlssfg::chosen_is_xefg() {
        return None;
    }
    let api = API.get()?;
    if !live() {
        return Some(format!("XeSS {} (waits for swap chain)", api.version));
    }
    let guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let state = guard.as_ref()?;
    let count = asked.min(state.max_interp).max(1);
    Some(if state.enabled {
        format!("XeSS {} {}x ({} generated per frame)", api.version, count + 1, count)
    } else {
        format!("XeSS {} ready ({}x in gameplay)", api.version, count + 1)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xefg_flags_match_sdk_constants() {
        assert_eq!(XEFG_INIT_FLAG_INVERTED_DEPTH, 1);
        assert_eq!(XEFG_RES_DEPTH, 1);
        assert_eq!(XEFG_RES_MOTION_VECTOR, 2);
    }
}
