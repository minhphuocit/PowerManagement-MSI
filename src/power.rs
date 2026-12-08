/// Power mode overlay GUIDs used by the undocumented powrprof.dll APIs.
/// Note: the documented GUID_POWERSCHEME_PERSONALITY Balanced GUID is
/// 381b4222-f694-41f0-9685-ff5bb260df2e, but these overlay APIs represent
/// Balanced as the null GUID.
/// Balanced:              00000000-0000-0000-0000-000000000000
/// Best Performance:      ded574b5-45a0-4f42-8737-46345c09c238
/// Best Power Efficiency: 961cc777-2547-4f9d-8174-7d86181b8a7a
use std::ptr;
use std::sync::{Once, OnceLock};

use windows_sys::Win32::Foundation::HMODULE;
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32};
/// GUID struct matching Windows GUID layout (128-bit)
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq)]
struct GUID {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

impl core::fmt::Debug for GUID {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "{:08x}-{:04x}-{:04x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
            self.data1,
            self.data2,
            self.data3,
            self.data4[0],
            self.data4[1],
            self.data4[2],
            self.data4[3],
            self.data4[4],
            self.data4[5],
            self.data4[6],
            self.data4[7],
        )
    }
}

const GUID_BALANCED: GUID = GUID {
    data1: 0x00000000,
    data2: 0x0000,
    data3: 0x0000,
    data4: [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
};

const GUID_BEST_PERFORMANCE: GUID = GUID {
    data1: 0xded574b5,
    data2: 0x45a0,
    data3: 0x4f42,
    data4: [0x87, 0x37, 0x46, 0x34, 0x5c, 0x09, 0xc2, 0x38],
};

const GUID_BEST_POWER_EFFICIENCY: GUID = GUID {
    data1: 0x961cc777,
    data2: 0x2547,
    data3: 0x4f9d,
    data4: [0x81, 0x74, 0x7d, 0x86, 0x18, 0x1b, 0x8a, 0x7a],
};

const MENU_ID_BALANCED: u32 = 1001;
const MENU_ID_BEST_PERFORMANCE: u32 = 1002;
const MENU_ID_BEST_POWER_EFFICIENCY: u32 = 1003;

// Function pointer types for powrprof.dll APIs.
type FnPowerGetOverlay = unsafe extern "system" fn(*mut GUID) -> u32;
type FnPowerSetOverlay = unsafe extern "system" fn(*const GUID) -> u32;

// ── Cached DLL handle ──────────────────────────────────────────
// powrprof.dll is a system DLL that stays loaded for the process lifetime.
// We load it once and cache the HMODULE to avoid repeated LoadLibraryW
// calls that would otherwise leak reference counts.

use crate::util::to_wide;

#[repr(transparent)]
struct SyncHmodule(HMODULE);

// SAFETY: This wrapper only shares a process module handle for powrprof.dll.
// The handle is initialized once, never mutated, and never freed through this
// type; it is only read to resolve function pointers.
unsafe impl Send for SyncHmodule {}
unsafe impl Sync for SyncHmodule {}

static POWRPROF_LIB: OnceLock<SyncHmodule> = OnceLock::new();
static LOG_NO_OVERLAY_GETTER: Once = Once::new();
static POWER_GET_EFFECTIVE_OVERLAY: OnceLock<Option<FnPowerGetOverlay>> = OnceLock::new();
static POWER_GET_ACTUAL_OVERLAY: OnceLock<Option<FnPowerGetOverlay>> = OnceLock::new();
static POWER_SET_ACTIVE_OVERLAY: OnceLock<Option<FnPowerSetOverlay>> = OnceLock::new();

fn get_powrprof_lib() -> Option<HMODULE> {
    let handle = POWRPROF_LIB.get_or_init(|| {
        let lib = unsafe { LoadLibraryExW(to_wide("powrprof.dll").as_ptr(), ptr::null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32) };
        if lib.is_null() {
            crate::debug_log!("Failed to load powrprof.dll");
        }
        SyncHmodule(lib)
    }).0;
    if handle.is_null() {
        None
    } else {
        Some(handle)
    }
}

/// Dynamically load a function from powrprof.dll by name.
/// The DLL handle is cached; only one LoadLibraryW call occurs per process.
unsafe fn load_powrprof_fn(name: &[u8]) -> Option<*const ()> {
    let lib = match get_powrprof_lib() {
        Some(lib) => lib,
        None => return None,
    };
    let proc = GetProcAddress(lib, name.as_ptr());
    if proc.is_none() {
        crate::debug_log!(
            "Failed to find {:?} in powrprof.dll",
            core::str::from_utf8(&name[..name.len() - 1]).unwrap_or("?")
        );
        return None;
    }
    Some(proc.unwrap() as *const ())
}

fn get_power_get_effective_overlay() -> Option<FnPowerGetOverlay> {
    *POWER_GET_EFFECTIVE_OVERLAY.get_or_init(|| unsafe {
        load_powrprof_fn(b"PowerGetEffectiveOverlayScheme\0")
            .map(|fp| core::mem::transmute::<*const (), FnPowerGetOverlay>(fp))
    })
}

fn get_power_get_actual_overlay() -> Option<FnPowerGetOverlay> {
    *POWER_GET_ACTUAL_OVERLAY.get_or_init(|| unsafe {
        load_powrprof_fn(b"PowerGetActualOverlayScheme\0")
            .map(|fp| core::mem::transmute::<*const (), FnPowerGetOverlay>(fp))
    })
}

fn get_power_set_active_overlay() -> Option<FnPowerSetOverlay> {
    *POWER_SET_ACTIVE_OVERLAY.get_or_init(|| unsafe {
        load_powrprof_fn(b"PowerSetActiveOverlayScheme\0")
            .map(|fp| core::mem::transmute::<*const (), FnPowerSetOverlay>(fp))
    })
}

unsafe fn call_overlay_getter(_name: &str, func: FnPowerGetOverlay) -> Result<GUID, u32> {
    let mut guid = GUID_BALANCED;
    let ret = func(&mut guid);
    if ret == 0 {
        Ok(guid)
    } else {
        crate::debug_log!("{} => ret={}, guid={:?}", _name, ret, guid);
        Err(ret)
    }
}

unsafe fn call_overlay_setter(_name: &str, func: FnPowerSetOverlay, guid: &GUID) -> u32 {
    let ret = func(guid);
    crate::debug_log!("{} => ret={}", _name, ret);
    ret
}

#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerMode {
    Balanced,
    BestPerformance,
    BestPowerEfficiency,
}

impl PowerMode {
    pub fn label(self) -> &'static str {
        match self {
            PowerMode::Balanced => "Cân bằng",
            PowerMode::BestPerformance => "Hiệu năng cao",
            PowerMode::BestPowerEfficiency => "Tiết kiệm điện",
        }
    }

    pub fn to_stored_u32(self) -> u32 {
        self as u32
    }

    pub fn from_stored_u32(value: u32) -> Option<Self> {
        match value {
            x if x == PowerMode::Balanced as u32 => Some(PowerMode::Balanced),
            x if x == PowerMode::BestPerformance as u32 => Some(PowerMode::BestPerformance),
            x if x == PowerMode::BestPowerEfficiency as u32 => Some(PowerMode::BestPowerEfficiency),
            _ => None,
        }
    }

    pub fn to_menu_id(self) -> u32 {
        match self {
            PowerMode::Balanced => MENU_ID_BALANCED,
            PowerMode::BestPerformance => MENU_ID_BEST_PERFORMANCE,
            PowerMode::BestPowerEfficiency => MENU_ID_BEST_POWER_EFFICIENCY,
        }
    }

    pub fn from_menu_id(id: u32) -> Option<Self> {
        match id {
            MENU_ID_BALANCED => Some(PowerMode::Balanced),
            MENU_ID_BEST_PERFORMANCE => Some(PowerMode::BestPerformance),
            MENU_ID_BEST_POWER_EFFICIENCY => Some(PowerMode::BestPowerEfficiency),
            _ => None,
        }
    }

    fn to_guid(self) -> GUID {
        match self {
            PowerMode::Balanced => GUID_BALANCED,
            PowerMode::BestPerformance => GUID_BEST_PERFORMANCE,
            PowerMode::BestPowerEfficiency => GUID_BEST_POWER_EFFICIENCY,
        }
    }

    fn from_guid(guid: &GUID) -> PowerMode {
        if *guid == GUID_BEST_PERFORMANCE {
            PowerMode::BestPerformance
        } else if *guid == GUID_BEST_POWER_EFFICIENCY {
            PowerMode::BestPowerEfficiency
        } else if *guid == GUID_BALANCED {
            PowerMode::Balanced
        } else {
            crate::debug_log!("Unknown power mode GUID: {:?}", guid);
            PowerMode::Balanced
        }
    }
}

/// Get the current active power mode overlay via Win32 API (dynamic load).
pub fn get_current_mode() -> PowerMode {
    unsafe {
        // Try PowerGetEffectiveOverlayScheme first
        if let Some(func) = get_power_get_effective_overlay() {
            match call_overlay_getter("PowerGetEffectiveOverlayScheme", func) {
                Ok(guid) => {
                    return PowerMode::from_guid(&guid);
                }
                Err(_ret) => {}
            }
        }

        // Fallback to PowerGetActualOverlayScheme
        if let Some(func) = get_power_get_actual_overlay() {
            match call_overlay_getter("PowerGetActualOverlayScheme", func) {
                Ok(guid) => {
                    return PowerMode::from_guid(&guid);
                }
                Err(_ret) => {
                    return PowerMode::Balanced;
                }
            }
        }

        LOG_NO_OVERLAY_GETTER.call_once(|| {
            crate::debug_log!("No overlay getter available, defaulting to Balanced");
        });
        PowerMode::Balanced
    }
}

/// Set the power mode overlay via Win32 API (dynamic load).
pub fn set_mode(mode: PowerMode) {
    let guid = mode.to_guid();
    crate::debug_log!("set_mode({:?}) => guid={:?}", mode, guid);

    unsafe {
        if let Some(func) = get_power_set_active_overlay() {
            let ret = call_overlay_setter("PowerSetActiveOverlayScheme", func, &guid);
            if ret != 0 {
                crate::debug_log!("WARNING: PowerSetActiveOverlayScheme failed (ret={})", ret);
            }
        }
    }
}

/// Unlike the legacy tray getter, return an error instead of assuming Balanced.
pub fn actual_mode() -> Result<PowerMode,String> {
    unsafe {
        let f = get_power_get_actual_overlay().or_else(get_power_get_effective_overlay).ok_or("Power overlay API unavailable")?;
        let g = call_overlay_getter("actual", f).map_err(|e| format!("Overlay read error {e}"))?;
        if g == GUID_BALANCED || g == GUID_BEST_PERFORMANCE || g == GUID_BEST_POWER_EFFICIENCY { Ok(PowerMode::from_guid(&g)) } else { Err(format!("Unknown overlay {g:?}")) }
    }
}
pub fn set_checked(mode: PowerMode) -> Result<(),String> {
    let f = get_power_set_active_overlay().ok_or("API Power Mode không khả dụng")?;
    let code = unsafe { f(&mode.to_guid()) };
    if code != 0 { return Err(format!("Lỗi ghi Power Mode {code}")); }
    if actual_mode()? != mode { return Err("Windows chưa xác nhận Power Mode yêu cầu".into()); }
    Ok(())
}

