//! C-ABI runtime bridge: `#[repr(C)]` layouts + panic-safe `extern "C"` shims.
//! Rust panics never unwind across the boundary (`catch_unwind` at every shim;
//! the workspace release profile uses the default unwind strategy so the
//! catches are live, while generated shim crates pin `panic = "abort"`).

use std::sync::atomic::{AtomicI64, Ordering};

/// 64-byte aligned arena header (cache-line aligned).
#[repr(C, align(64))]
pub struct VexArenaC {
    pub ptr: *mut u8,
    pub len: usize,
    pub cap: usize,
    pub align: usize,
}
unsafe impl Send for VexArenaC {}
unsafe impl Sync for VexArenaC {}

#[repr(C)]
pub struct VexShared {
    pub ptr: *mut u8,
    pub generation: u64,
}

#[repr(C, align(64))]
pub struct VexTensorC {
    pub data: *mut f32,
    pub rows: usize,
    pub cols: usize,
}

const _: () = assert!(std::mem::size_of::<VexArenaC>() % 64 == 0);
const _: () = assert!(std::mem::align_of::<VexArenaC>() == 64);
const _: () = assert!(std::mem::align_of::<VexTensorC>() == 64);
const _: () = assert!(std::mem::size_of::<VexShared>() == 16);

static LAST_ERROR: AtomicI64 = AtomicI64::new(0);

#[unsafe(no_mangle)]
pub extern "C" fn arrow_last_error() -> i64 {
    LAST_ERROR.load(Ordering::Relaxed)
}

#[unsafe(no_mangle)]
pub extern "C" fn arrow_arena_alloc(size: usize, align: usize) -> *mut u8 {
    let r = std::panic::catch_unwind(|| {
        let layout = std::alloc::Layout::from_size_align(
            size.max(1),
            if align == 0 {
                64
            } else {
                align.next_power_of_two().min(4096)
            },
        )
        .unwrap_or(std::alloc::Layout::new::<u8>());
        unsafe { std::alloc::alloc(layout) }
    });
    match r {
        Ok(p) => p,
        Err(_) => {
            LAST_ERROR.store(-1, Ordering::Relaxed);
            std::ptr::null_mut()
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn arrow_arena_free(ptr: *mut u8, size: usize, align: usize) {
    if ptr.is_null() || size == 0 {
        return;
    }
    let _ = std::panic::catch_unwind(|| {
        let layout = std::alloc::Layout::from_size_align(
            size,
            if align == 0 {
                64
            } else {
                align.next_power_of_two().min(4096)
            },
        )
        .unwrap_or(std::alloc::Layout::new::<u8>());
        unsafe { std::alloc::dealloc(ptr, layout) }
    });
}

/// SIMD-friendly f32 dot with scalar remainder (handles lengths 0,1,13,67...).
#[unsafe(no_mangle)]
pub extern "C" fn arrow_tensor_dot(a: *const f32, b: *const f32, n: usize) -> f32 {
    if a.is_null() || b.is_null() || n == 0 {
        return 0.0;
    }
    let r = std::panic::catch_unwind(|| {
        let (a, b) = unsafe {
            (
                std::slice::from_raw_parts(a, n),
                std::slice::from_raw_parts(b, n),
            )
        };
        let mut acc = [0.0f32; 8];
        let mut i = 0;
        while i + 8 <= n {
            for t in 0..8 {
                acc[t] += a[i + t] * b[i + t];
            }
            i += 8;
        }
        let mut s: f32 = acc.iter().sum();
        while i < n {
            s += a[i] * b[i];
            i += 1;
        }
        s
    });
    r.unwrap_or(0.0)
}

/// Balanced-ternary add of two values in [-121, 121] presented as i32.
#[unsafe(no_mangle)]
pub extern "C" fn arrow_ternary_add(a: i32, b: i32) -> i32 {
    let r = std::panic::catch_unwind(|| {
        let ta = crate::backend::encode_balanced_ternary(a as i64);
        let tb = crate::backend::encode_balanced_ternary(b as i64);
        let n = ta.len().max(tb.len());
        let mut carry = crate::backend::Trit::ZERO;
        let mut out = Vec::with_capacity(n + 1);
        for i in 0..n {
            let x = ta.get(i).copied().unwrap_or(crate::backend::Trit::ZERO);
            let y = tb.get(i).copied().unwrap_or(crate::backend::Trit::ZERO);
            let (s, c1) = x.add(y);
            let (s2, c2) = s.add(carry);
            carry = if c1 == crate::backend::Trit::ZERO {
                c2
            } else {
                c1
            };
            out.push(s2);
        }
        if carry != crate::backend::Trit::ZERO {
            out.push(carry);
        }
        crate::backend::decode_balanced_ternary(&out) as i32
    });
    r.unwrap_or(0)
}

/// Generic panic-safe shim for `extern "rust"` crate calls (bevy/candle/...):
/// runs `f` under catch_unwind; returns status code, never unwinds into C.
pub fn arrow_call_safely<F: FnOnce() + std::panic::UnwindSafe>(f: F) -> i32 {
    match std::panic::catch_unwind(f) {
        Ok(()) => 0,
        Err(_) => {
            LAST_ERROR.store(-2, Ordering::Relaxed);
            -2
        }
    }
}

/// Known crates resolvable through Cargo staticlib C-ABI shims.
pub const KNOWN_CRATES: &[&str] = &[
    "bevy",
    "candle",
    "candle-core",
    "rapier3d",
    "nalgebra",
    "rand",
    "glam",
];

pub fn shim_manifest(crate_name: &str) -> String {
    format!(
        "[package]\nname = \"arrow_shim_{crate_name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[lib]\ncrate-type = [\"staticlib\"]\n\n[dependencies]\n{crate_name} = \"*\"\n\n[profile.release]\npanic = \"abort\"\n"
    )
}
