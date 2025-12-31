//! Safe Rust wrappers for the Impeller C API
//!
//! This module provides safe, idiomatic Rust wrappers around the raw FFI bindings.

pub mod sys;

mod context;
mod display_list;
mod paint;
mod path;
mod surface;
mod texture;

pub use context::*;
pub use display_list::*;
pub use paint::*;
pub use path::*;
pub use surface::*;
pub use texture::*;
pub use sys::{
    ImpellerBlendMode, ImpellerBlurStyle, ImpellerClipOperation, ImpellerColor, ImpellerColorSpace,
    ImpellerDrawStyle, ImpellerFillType, ImpellerISize, ImpellerMatrix, ImpellerPixelFormat,
    ImpellerPoint, ImpellerRect, ImpellerRoundingRadii, ImpellerStrokeCap, ImpellerStrokeJoin,
    ImpellerTextureSampling, ImpellerTileMode, IMPELLER_VERSION,
};

/// Check that the linked library version matches what we expect
pub fn check_version() -> Result<u32, String> {
    let lib_version = unsafe { sys::ImpellerGetVersion() };
    if lib_version != IMPELLER_VERSION {
        return Err(format!(
            "Impeller version mismatch: expected {}, got {}",
            IMPELLER_VERSION, lib_version
        ));
    }
    Ok(lib_version)
}
