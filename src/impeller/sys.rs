//! Raw FFI bindings to libimpeller
//!
//! This module contains unsafe FFI bindings to the Impeller C API.
//! These should be used through the safe wrappers in the parent module.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]

use std::ffi::c_void;
use std::os::raw::c_char;

// =============================================================================
// Version
// =============================================================================

pub const IMPELLER_VERSION_VARIANT: u32 = 1;
pub const IMPELLER_VERSION_MAJOR: u32 = 1;
pub const IMPELLER_VERSION_MINOR: u32 = 4;
pub const IMPELLER_VERSION_PATCH: u32 = 0;

#[inline]
pub const fn IMPELLER_MAKE_VERSION(variant: u32, major: u32, minor: u32, patch: u32) -> u32 {
    ((variant) << 29) | ((major) << 22) | ((minor) << 12) | (patch)
}

pub const IMPELLER_VERSION: u32 = IMPELLER_MAKE_VERSION(
    IMPELLER_VERSION_VARIANT,
    IMPELLER_VERSION_MAJOR,
    IMPELLER_VERSION_MINOR,
    IMPELLER_VERSION_PATCH,
);

// =============================================================================
// Opaque Handle Types
// =============================================================================

macro_rules! define_handle {
    ($name:ident) => {
        #[repr(C)]
        pub struct $name {
            _private: [u8; 0],
        }
    };
}

define_handle!(ImpellerContext_);
define_handle!(ImpellerDisplayList_);
define_handle!(ImpellerDisplayListBuilder_);
define_handle!(ImpellerPaint_);
define_handle!(ImpellerColorFilter_);
define_handle!(ImpellerColorSource_);
define_handle!(ImpellerImageFilter_);
define_handle!(ImpellerMaskFilter_);
define_handle!(ImpellerTypographyContext_);
define_handle!(ImpellerParagraph_);
define_handle!(ImpellerParagraphBuilder_);
define_handle!(ImpellerParagraphStyle_);
define_handle!(ImpellerLineMetrics_);
define_handle!(ImpellerGlyphInfo_);
define_handle!(ImpellerPath_);
define_handle!(ImpellerPathBuilder_);
define_handle!(ImpellerSurface_);
define_handle!(ImpellerTexture_);
define_handle!(ImpellerVulkanSwapchain_);
define_handle!(ImpellerFragmentProgram_);

pub type ImpellerContext = *mut ImpellerContext_;
pub type ImpellerDisplayList = *mut ImpellerDisplayList_;
pub type ImpellerDisplayListBuilder = *mut ImpellerDisplayListBuilder_;
pub type ImpellerPaint = *mut ImpellerPaint_;
pub type ImpellerColorFilter = *mut ImpellerColorFilter_;
pub type ImpellerColorSource = *mut ImpellerColorSource_;
pub type ImpellerImageFilter = *mut ImpellerImageFilter_;
pub type ImpellerMaskFilter = *mut ImpellerMaskFilter_;
pub type ImpellerTypographyContext = *mut ImpellerTypographyContext_;
pub type ImpellerParagraph = *mut ImpellerParagraph_;
pub type ImpellerParagraphBuilder = *mut ImpellerParagraphBuilder_;
pub type ImpellerParagraphStyle = *mut ImpellerParagraphStyle_;
pub type ImpellerLineMetrics = *mut ImpellerLineMetrics_;
pub type ImpellerGlyphInfo = *mut ImpellerGlyphInfo_;
pub type ImpellerPath = *mut ImpellerPath_;
pub type ImpellerPathBuilder = *mut ImpellerPathBuilder_;
pub type ImpellerSurface = *mut ImpellerSurface_;
pub type ImpellerTexture = *mut ImpellerTexture_;
pub type ImpellerVulkanSwapchain = *mut ImpellerVulkanSwapchain_;
pub type ImpellerFragmentProgram = *mut ImpellerFragmentProgram_;

// =============================================================================
// Callback Types
// =============================================================================

pub type ImpellerCallback = Option<unsafe extern "C" fn(user_data: *mut c_void)>;

pub type ImpellerProcAddressCallback = Option<
    unsafe extern "C" fn(proc_name: *const c_char, user_data: *mut c_void) -> *mut c_void,
>;

pub type ImpellerVulkanProcAddressCallback = Option<
    unsafe extern "C" fn(
        vulkan_instance: *mut c_void,
        vulkan_proc_name: *const c_char,
        user_data: *mut c_void,
    ) -> *mut c_void,
>;

// =============================================================================
// Enumerations
// =============================================================================

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ImpellerFillType {
    NonZero = 0,
    Odd = 1,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ImpellerClipOperation {
    Difference = 0,
    Intersect = 1,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ImpellerBlendMode {
    Clear = 0,
    Source = 1,
    Destination = 2,
    SourceOver = 3,
    DestinationOver = 4,
    SourceIn = 5,
    DestinationIn = 6,
    SourceOut = 7,
    DestinationOut = 8,
    SourceATop = 9,
    DestinationATop = 10,
    Xor = 11,
    Plus = 12,
    Modulate = 13,
    Screen = 14,
    Overlay = 15,
    Darken = 16,
    Lighten = 17,
    ColorDodge = 18,
    ColorBurn = 19,
    HardLight = 20,
    SoftLight = 21,
    Difference = 22,
    Exclusion = 23,
    Multiply = 24,
    Hue = 25,
    Saturation = 26,
    Color = 27,
    Luminosity = 28,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ImpellerDrawStyle {
    Fill = 0,
    Stroke = 1,
    StrokeAndFill = 2,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ImpellerStrokeCap {
    Butt = 0,
    Round = 1,
    Square = 2,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ImpellerStrokeJoin {
    Miter = 0,
    Round = 1,
    Bevel = 2,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Default)]
pub enum ImpellerPixelFormat {
    #[default]
    RGBA8888 = 0,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ImpellerTextureSampling {
    NearestNeighbor = 0,
    Linear = 1,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ImpellerTileMode {
    Clamp = 0,
    Repeat = 1,
    Mirror = 2,
    Decal = 3,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ImpellerBlurStyle {
    Normal = 0,
    Solid = 1,
    Outer = 2,
    Inner = 3,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ImpellerColorSpace {
    SRGB = 0,
    ExtendedSRGB = 1,
    DisplayP3 = 2,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ImpellerFontWeight {
    W100 = 0, // Thin
    W200 = 1, // Extra-Light
    W300 = 2, // Light
    W400 = 3, // Normal/Regular
    W500 = 4, // Medium
    W600 = 5, // Semi-bold
    W700 = 6, // Bold
    W800 = 7, // Extra-Bold
    W900 = 8, // Black
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ImpellerFontStyle {
    Normal = 0,
    Italic = 1,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ImpellerTextAlignment {
    Left = 0,
    Right = 1,
    Center = 2,
    Justify = 3,
    Start = 4,
    End = 5,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ImpellerTextDirection {
    RTL = 0,
    LTR = 1,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ImpellerTextDecorationType {
    None = 0,
    Underline = 1,
    Overline = 2,
    LineThrough = 4,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ImpellerTextDecorationStyle {
    Solid = 0,
    Double = 1,
    Dotted = 2,
    Dashed = 3,
    Wavy = 4,
}

// =============================================================================
// Structs
// =============================================================================

#[repr(C)]
#[derive(Debug, Copy, Clone, Default)]
pub struct ImpellerRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, Default)]
pub struct ImpellerPoint {
    pub x: f32,
    pub y: f32,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, Default)]
pub struct ImpellerSize {
    pub width: f32,
    pub height: f32,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, Default)]
pub struct ImpellerISize {
    pub width: i64,
    pub height: i64,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, Default)]
pub struct ImpellerRange {
    pub start: u64,
    pub end: u64,
}

/// A 4x4 transformation matrix using column-major storage.
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct ImpellerMatrix {
    pub m: [f32; 16],
}

impl Default for ImpellerMatrix {
    fn default() -> Self {
        Self::identity()
    }
}

impl ImpellerMatrix {
    pub const fn identity() -> Self {
        Self {
            m: [
                1.0, 0.0, 0.0, 0.0,
                0.0, 1.0, 0.0, 0.0,
                0.0, 0.0, 1.0, 0.0,
                0.0, 0.0, 0.0, 1.0,
            ],
        }
    }
}

/// A 4x5 matrix for color transformations.
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct ImpellerColorMatrix {
    pub m: [f32; 20],
}

impl Default for ImpellerColorMatrix {
    fn default() -> Self {
        Self::identity()
    }
}

impl ImpellerColorMatrix {
    pub const fn identity() -> Self {
        Self {
            m: [
                1.0, 0.0, 0.0, 0.0, 0.0,
                0.0, 1.0, 0.0, 0.0, 0.0,
                0.0, 0.0, 1.0, 0.0, 0.0,
                0.0, 0.0, 0.0, 1.0, 0.0,
            ],
        }
    }
}

#[repr(C)]
#[derive(Debug, Copy, Clone, Default)]
pub struct ImpellerRoundingRadii {
    pub top_left: ImpellerPoint,
    pub bottom_left: ImpellerPoint,
    pub top_right: ImpellerPoint,
    pub bottom_right: ImpellerPoint,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct ImpellerColor {
    pub red: f32,
    pub green: f32,
    pub blue: f32,
    pub alpha: f32,
    pub color_space: ImpellerColorSpace,
}

impl Default for ImpellerColor {
    fn default() -> Self {
        Self {
            red: 0.0,
            green: 0.0,
            blue: 0.0,
            alpha: 1.0,
            color_space: ImpellerColorSpace::SRGB,
        }
    }
}

impl ImpellerColor {
    pub const fn new(red: f32, green: f32, blue: f32, alpha: f32) -> Self {
        Self {
            red,
            green,
            blue,
            alpha,
            color_space: ImpellerColorSpace::SRGB,
        }
    }

    pub const fn white() -> Self {
        Self::new(1.0, 1.0, 1.0, 1.0)
    }

    pub const fn black() -> Self {
        Self::new(0.0, 0.0, 0.0, 1.0)
    }

    pub const fn red() -> Self {
        Self::new(1.0, 0.0, 0.0, 1.0)
    }

    pub const fn green() -> Self {
        Self::new(0.0, 1.0, 0.0, 1.0)
    }

    pub const fn blue() -> Self {
        Self::new(0.0, 0.0, 1.0, 1.0)
    }

    pub const fn yellow() -> Self {
        Self::new(1.0, 1.0, 0.0, 1.0)
    }

    pub const fn cyan() -> Self {
        Self::new(0.0, 1.0, 1.0, 1.0)
    }

    pub const fn magenta() -> Self {
        Self::new(1.0, 0.0, 1.0, 1.0)
    }

    pub const fn transparent() -> Self {
        Self::new(0.0, 0.0, 0.0, 0.0)
    }
}

#[repr(C)]
#[derive(Debug, Copy, Clone, Default)]
pub struct ImpellerTextureDescriptor {
    pub pixel_format: ImpellerPixelFormat,
    pub size: ImpellerISize,
    pub mip_count: u32,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct ImpellerMapping {
    pub data: *const u8,
    pub length: u64,
    pub on_release: ImpellerCallback,
}

impl Default for ImpellerMapping {
    fn default() -> Self {
        Self {
            data: std::ptr::null(),
            length: 0,
            on_release: None,
        }
    }
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct ImpellerContextVulkanSettings {
    pub user_data: *mut c_void,
    pub proc_address_callback: ImpellerVulkanProcAddressCallback,
    pub enable_vulkan_validation: bool,
}

impl Default for ImpellerContextVulkanSettings {
    fn default() -> Self {
        Self {
            user_data: std::ptr::null_mut(),
            proc_address_callback: None,
            enable_vulkan_validation: false,
        }
    }
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct ImpellerContextVulkanInfo {
    pub vk_instance: *mut c_void,
    pub vk_physical_device: *mut c_void,
    pub vk_logical_device: *mut c_void,
    pub graphics_queue_family_index: u32,
    pub graphics_queue_index: u32,
}

impl Default for ImpellerContextVulkanInfo {
    fn default() -> Self {
        Self {
            vk_instance: std::ptr::null_mut(),
            vk_physical_device: std::ptr::null_mut(),
            vk_logical_device: std::ptr::null_mut(),
            graphics_queue_family_index: 0,
            graphics_queue_index: 0,
        }
    }
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct ImpellerTextDecoration {
    pub types: i32,
    pub color: ImpellerColor,
    pub style: ImpellerTextDecorationStyle,
    pub thickness_multiplier: f32,
}

impl Default for ImpellerTextDecoration {
    fn default() -> Self {
        Self {
            types: ImpellerTextDecorationType::None as i32,
            color: ImpellerColor::black(),
            style: ImpellerTextDecorationStyle::Solid,
            thickness_multiplier: 1.0,
        }
    }
}

// =============================================================================
// External Functions
// =============================================================================

#[link(name = "impeller")]
extern "C" {
    // Version
    pub fn ImpellerGetVersion() -> u32;

    // Context
    pub fn ImpellerContextCreateOpenGLESNew(
        version: u32,
        gl_proc_address_callback: ImpellerProcAddressCallback,
        gl_proc_address_callback_user_data: *mut c_void,
    ) -> ImpellerContext;

    pub fn ImpellerContextCreateVulkanNew(
        version: u32,
        settings: *const ImpellerContextVulkanSettings,
    ) -> ImpellerContext;

    pub fn ImpellerContextRetain(context: ImpellerContext);
    pub fn ImpellerContextRelease(context: ImpellerContext);
    pub fn ImpellerContextGetVulkanInfo(
        context: ImpellerContext,
        out_vulkan_info: *mut ImpellerContextVulkanInfo,
    ) -> bool;

    // Vulkan Swapchain
    pub fn ImpellerVulkanSwapchainCreateNew(
        context: ImpellerContext,
        vulkan_surface_khr: *mut c_void,
    ) -> ImpellerVulkanSwapchain;
    pub fn ImpellerVulkanSwapchainRetain(swapchain: ImpellerVulkanSwapchain);
    pub fn ImpellerVulkanSwapchainRelease(swapchain: ImpellerVulkanSwapchain);
    pub fn ImpellerVulkanSwapchainAcquireNextSurfaceNew(
        swapchain: ImpellerVulkanSwapchain,
    ) -> ImpellerSurface;
    pub fn ImpellerVulkanSwapchainUpdateSurfaceSize(
        swapchain: ImpellerVulkanSwapchain,
        size: *const ImpellerISize,
    );

    // Surface
    pub fn ImpellerSurfaceCreateWrappedFBONew(
        context: ImpellerContext,
        fbo: u64,
        format: ImpellerPixelFormat,
        size: *const ImpellerISize,
    ) -> ImpellerSurface;
    pub fn ImpellerSurfaceRetain(surface: ImpellerSurface);
    pub fn ImpellerSurfaceRelease(surface: ImpellerSurface);
    pub fn ImpellerSurfaceDrawDisplayList(
        surface: ImpellerSurface,
        display_list: ImpellerDisplayList,
    ) -> bool;
    pub fn ImpellerSurfacePresent(surface: ImpellerSurface) -> bool;

    // Path
    pub fn ImpellerPathRetain(path: ImpellerPath);
    pub fn ImpellerPathRelease(path: ImpellerPath);
    pub fn ImpellerPathGetBounds(path: ImpellerPath, out_bounds: *mut ImpellerRect);

    // Path Builder
    pub fn ImpellerPathBuilderNew() -> ImpellerPathBuilder;
    pub fn ImpellerPathBuilderRetain(builder: ImpellerPathBuilder);
    pub fn ImpellerPathBuilderRelease(builder: ImpellerPathBuilder);
    pub fn ImpellerPathBuilderMoveTo(builder: ImpellerPathBuilder, location: *const ImpellerPoint);
    pub fn ImpellerPathBuilderLineTo(builder: ImpellerPathBuilder, location: *const ImpellerPoint);
    pub fn ImpellerPathBuilderQuadraticCurveTo(
        builder: ImpellerPathBuilder,
        control_point: *const ImpellerPoint,
        end_point: *const ImpellerPoint,
    );
    pub fn ImpellerPathBuilderCubicCurveTo(
        builder: ImpellerPathBuilder,
        control_point_1: *const ImpellerPoint,
        control_point_2: *const ImpellerPoint,
        end_point: *const ImpellerPoint,
    );
    pub fn ImpellerPathBuilderAddRect(builder: ImpellerPathBuilder, rect: *const ImpellerRect);
    pub fn ImpellerPathBuilderAddArc(
        builder: ImpellerPathBuilder,
        oval_bounds: *const ImpellerRect,
        start_angle_degrees: f32,
        end_angle_degrees: f32,
    );
    pub fn ImpellerPathBuilderAddOval(
        builder: ImpellerPathBuilder,
        oval_bounds: *const ImpellerRect,
    );
    pub fn ImpellerPathBuilderAddRoundedRect(
        builder: ImpellerPathBuilder,
        rect: *const ImpellerRect,
        rounding_radii: *const ImpellerRoundingRadii,
    );
    pub fn ImpellerPathBuilderClose(builder: ImpellerPathBuilder);
    pub fn ImpellerPathBuilderCopyPathNew(
        builder: ImpellerPathBuilder,
        fill: ImpellerFillType,
    ) -> ImpellerPath;
    pub fn ImpellerPathBuilderTakePathNew(
        builder: ImpellerPathBuilder,
        fill: ImpellerFillType,
    ) -> ImpellerPath;

    // Paint
    pub fn ImpellerPaintNew() -> ImpellerPaint;
    pub fn ImpellerPaintRetain(paint: ImpellerPaint);
    pub fn ImpellerPaintRelease(paint: ImpellerPaint);
    pub fn ImpellerPaintSetColor(paint: ImpellerPaint, color: *const ImpellerColor);
    pub fn ImpellerPaintSetBlendMode(paint: ImpellerPaint, mode: ImpellerBlendMode);
    pub fn ImpellerPaintSetDrawStyle(paint: ImpellerPaint, style: ImpellerDrawStyle);
    pub fn ImpellerPaintSetStrokeCap(paint: ImpellerPaint, cap: ImpellerStrokeCap);
    pub fn ImpellerPaintSetStrokeJoin(paint: ImpellerPaint, join: ImpellerStrokeJoin);
    pub fn ImpellerPaintSetStrokeWidth(paint: ImpellerPaint, width: f32);
    pub fn ImpellerPaintSetStrokeMiter(paint: ImpellerPaint, miter: f32);
    pub fn ImpellerPaintSetColorFilter(paint: ImpellerPaint, color_filter: ImpellerColorFilter);
    pub fn ImpellerPaintSetColorSource(paint: ImpellerPaint, color_source: ImpellerColorSource);
    pub fn ImpellerPaintSetImageFilter(paint: ImpellerPaint, image_filter: ImpellerImageFilter);
    pub fn ImpellerPaintSetMaskFilter(paint: ImpellerPaint, mask_filter: ImpellerMaskFilter);

    // Texture
    pub fn ImpellerTextureCreateWithContentsNew(
        context: ImpellerContext,
        descriptor: *const ImpellerTextureDescriptor,
        contents: *const ImpellerMapping,
        contents_on_release_user_data: *mut c_void,
    ) -> ImpellerTexture;
    pub fn ImpellerTextureRetain(texture: ImpellerTexture);
    pub fn ImpellerTextureRelease(texture: ImpellerTexture);
    
    // Render Target Texture (offscreen rendering)
    pub fn ImpellerTextureCreateRenderTargetNew(
        context: ImpellerContext,
        size: *const ImpellerISize,
    ) -> ImpellerTexture;
    pub fn ImpellerTextureGetSize(
        texture: ImpellerTexture,
        size: *mut ImpellerISize,
    ) -> bool;
    pub fn ImpellerTextureDownloadContents(
        context: ImpellerContext,
        texture: ImpellerTexture,
        buffer: *mut u8,
        buffer_size: u64,
    ) -> bool;
    
    // Surface from Render Target Texture
    pub fn ImpellerSurfaceCreateRenderTargetTextureNew(
        context: ImpellerContext,
        texture: ImpellerTexture,
    ) -> ImpellerSurface;

    // Color Sources
    pub fn ImpellerColorSourceRetain(color_source: ImpellerColorSource);
    pub fn ImpellerColorSourceRelease(color_source: ImpellerColorSource);
    pub fn ImpellerColorSourceCreateLinearGradientNew(
        start_point: *const ImpellerPoint,
        end_point: *const ImpellerPoint,
        stop_count: u32,
        colors: *const ImpellerColor,
        stops: *const f32,
        tile_mode: ImpellerTileMode,
        transformation: *const ImpellerMatrix,
    ) -> ImpellerColorSource;
    pub fn ImpellerColorSourceCreateRadialGradientNew(
        center: *const ImpellerPoint,
        radius: f32,
        stop_count: u32,
        colors: *const ImpellerColor,
        stops: *const f32,
        tile_mode: ImpellerTileMode,
        transformation: *const ImpellerMatrix,
    ) -> ImpellerColorSource;
    pub fn ImpellerColorSourceCreateSweepGradientNew(
        center: *const ImpellerPoint,
        start: f32,
        end: f32,
        stop_count: u32,
        colors: *const ImpellerColor,
        stops: *const f32,
        tile_mode: ImpellerTileMode,
        transformation: *const ImpellerMatrix,
    ) -> ImpellerColorSource;
    pub fn ImpellerColorSourceCreateImageNew(
        image: ImpellerTexture,
        horizontal_tile_mode: ImpellerTileMode,
        vertical_tile_mode: ImpellerTileMode,
        sampling: ImpellerTextureSampling,
        transformation: *const ImpellerMatrix,
    ) -> ImpellerColorSource;

    // Color Filters
    pub fn ImpellerColorFilterRetain(color_filter: ImpellerColorFilter);
    pub fn ImpellerColorFilterRelease(color_filter: ImpellerColorFilter);
    pub fn ImpellerColorFilterCreateBlendNew(
        color: *const ImpellerColor,
        blend_mode: ImpellerBlendMode,
    ) -> ImpellerColorFilter;
    pub fn ImpellerColorFilterCreateColorMatrixNew(
        color_matrix: *const ImpellerColorMatrix,
    ) -> ImpellerColorFilter;

    // Mask Filters
    pub fn ImpellerMaskFilterRetain(mask_filter: ImpellerMaskFilter);
    pub fn ImpellerMaskFilterRelease(mask_filter: ImpellerMaskFilter);
    pub fn ImpellerMaskFilterCreateBlurNew(
        style: ImpellerBlurStyle,
        sigma: f32,
    ) -> ImpellerMaskFilter;

    // Image Filters
    pub fn ImpellerImageFilterRetain(image_filter: ImpellerImageFilter);
    pub fn ImpellerImageFilterRelease(image_filter: ImpellerImageFilter);
    pub fn ImpellerImageFilterCreateBlurNew(
        x_sigma: f32,
        y_sigma: f32,
        tile_mode: ImpellerTileMode,
    ) -> ImpellerImageFilter;
    pub fn ImpellerImageFilterCreateDilateNew(x_radius: f32, y_radius: f32) -> ImpellerImageFilter;
    pub fn ImpellerImageFilterCreateErodeNew(x_radius: f32, y_radius: f32) -> ImpellerImageFilter;
    pub fn ImpellerImageFilterCreateMatrixNew(
        matrix: *const ImpellerMatrix,
        sampling: ImpellerTextureSampling,
    ) -> ImpellerImageFilter;
    pub fn ImpellerImageFilterCreateComposeNew(
        outer: ImpellerImageFilter,
        inner: ImpellerImageFilter,
    ) -> ImpellerImageFilter;

    // Display List
    pub fn ImpellerDisplayListRetain(display_list: ImpellerDisplayList);
    pub fn ImpellerDisplayListRelease(display_list: ImpellerDisplayList);

    // Display List Builder
    pub fn ImpellerDisplayListBuilderNew(cull_rect: *const ImpellerRect) -> ImpellerDisplayListBuilder;
    pub fn ImpellerDisplayListBuilderRetain(builder: ImpellerDisplayListBuilder);
    pub fn ImpellerDisplayListBuilderRelease(builder: ImpellerDisplayListBuilder);
    pub fn ImpellerDisplayListBuilderCreateDisplayListNew(
        builder: ImpellerDisplayListBuilder,
    ) -> ImpellerDisplayList;

    // Transform stack
    pub fn ImpellerDisplayListBuilderSave(builder: ImpellerDisplayListBuilder);
    pub fn ImpellerDisplayListBuilderSaveLayer(
        builder: ImpellerDisplayListBuilder,
        bounds: *const ImpellerRect,
        paint: ImpellerPaint,
        backdrop: ImpellerImageFilter,
    );
    pub fn ImpellerDisplayListBuilderRestore(builder: ImpellerDisplayListBuilder);
    pub fn ImpellerDisplayListBuilderScale(
        builder: ImpellerDisplayListBuilder,
        x_scale: f32,
        y_scale: f32,
    );
    pub fn ImpellerDisplayListBuilderRotate(builder: ImpellerDisplayListBuilder, angle_degrees: f32);
    pub fn ImpellerDisplayListBuilderTranslate(
        builder: ImpellerDisplayListBuilder,
        x_translation: f32,
        y_translation: f32,
    );
    pub fn ImpellerDisplayListBuilderTransform(
        builder: ImpellerDisplayListBuilder,
        transform: *const ImpellerMatrix,
    );
    pub fn ImpellerDisplayListBuilderSetTransform(
        builder: ImpellerDisplayListBuilder,
        transform: *const ImpellerMatrix,
    );
    pub fn ImpellerDisplayListBuilderGetTransform(
        builder: ImpellerDisplayListBuilder,
        out_transform: *mut ImpellerMatrix,
    );
    pub fn ImpellerDisplayListBuilderResetTransform(builder: ImpellerDisplayListBuilder);
    pub fn ImpellerDisplayListBuilderGetSaveCount(builder: ImpellerDisplayListBuilder) -> u32;
    pub fn ImpellerDisplayListBuilderRestoreToCount(builder: ImpellerDisplayListBuilder, count: u32);

    // Clipping
    pub fn ImpellerDisplayListBuilderClipRect(
        builder: ImpellerDisplayListBuilder,
        rect: *const ImpellerRect,
        op: ImpellerClipOperation,
    );
    pub fn ImpellerDisplayListBuilderClipOval(
        builder: ImpellerDisplayListBuilder,
        oval_bounds: *const ImpellerRect,
        op: ImpellerClipOperation,
    );
    pub fn ImpellerDisplayListBuilderClipRoundedRect(
        builder: ImpellerDisplayListBuilder,
        rect: *const ImpellerRect,
        radii: *const ImpellerRoundingRadii,
        op: ImpellerClipOperation,
    );
    pub fn ImpellerDisplayListBuilderClipPath(
        builder: ImpellerDisplayListBuilder,
        path: ImpellerPath,
        op: ImpellerClipOperation,
    );

    // Drawing shapes
    pub fn ImpellerDisplayListBuilderDrawPaint(
        builder: ImpellerDisplayListBuilder,
        paint: ImpellerPaint,
    );
    pub fn ImpellerDisplayListBuilderDrawLine(
        builder: ImpellerDisplayListBuilder,
        from: *const ImpellerPoint,
        to: *const ImpellerPoint,
        paint: ImpellerPaint,
    );
    pub fn ImpellerDisplayListBuilderDrawDashedLine(
        builder: ImpellerDisplayListBuilder,
        from: *const ImpellerPoint,
        to: *const ImpellerPoint,
        on_length: f32,
        off_length: f32,
        paint: ImpellerPaint,
    );
    pub fn ImpellerDisplayListBuilderDrawRect(
        builder: ImpellerDisplayListBuilder,
        rect: *const ImpellerRect,
        paint: ImpellerPaint,
    );
    pub fn ImpellerDisplayListBuilderDrawOval(
        builder: ImpellerDisplayListBuilder,
        oval_bounds: *const ImpellerRect,
        paint: ImpellerPaint,
    );
    pub fn ImpellerDisplayListBuilderDrawRoundedRect(
        builder: ImpellerDisplayListBuilder,
        rect: *const ImpellerRect,
        radii: *const ImpellerRoundingRadii,
        paint: ImpellerPaint,
    );
    pub fn ImpellerDisplayListBuilderDrawRoundedRectDifference(
        builder: ImpellerDisplayListBuilder,
        outer_rect: *const ImpellerRect,
        outer_radii: *const ImpellerRoundingRadii,
        inner_rect: *const ImpellerRect,
        inner_radii: *const ImpellerRoundingRadii,
        paint: ImpellerPaint,
    );
    pub fn ImpellerDisplayListBuilderDrawPath(
        builder: ImpellerDisplayListBuilder,
        path: ImpellerPath,
        paint: ImpellerPaint,
    );
    pub fn ImpellerDisplayListBuilderDrawDisplayList(
        builder: ImpellerDisplayListBuilder,
        display_list: ImpellerDisplayList,
        opacity: f32,
    );
    pub fn ImpellerDisplayListBuilderDrawTexture(
        builder: ImpellerDisplayListBuilder,
        texture: ImpellerTexture,
        point: *const ImpellerPoint,
        sampling: ImpellerTextureSampling,
        paint: ImpellerPaint,
    );
    pub fn ImpellerDisplayListBuilderDrawTextureRect(
        builder: ImpellerDisplayListBuilder,
        texture: ImpellerTexture,
        src_rect: *const ImpellerRect,
        dst_rect: *const ImpellerRect,
        sampling: ImpellerTextureSampling,
        paint: ImpellerPaint,
    );
    pub fn ImpellerDisplayListBuilderDrawShadow(
        builder: ImpellerDisplayListBuilder,
        path: ImpellerPath,
        color: *const ImpellerColor,
        elevation: f32,
        occluder_is_transparent: bool,
        device_pixel_ratio: f32,
    );

    // Typography Context
    pub fn ImpellerTypographyContextNew() -> ImpellerTypographyContext;
    pub fn ImpellerTypographyContextRetain(context: ImpellerTypographyContext);
    pub fn ImpellerTypographyContextRelease(context: ImpellerTypographyContext);
    pub fn ImpellerTypographyContextRegisterFont(
        context: ImpellerTypographyContext,
        contents: *const ImpellerMapping,
        contents_on_release_user_data: *mut c_void,
        family_name_alias: *const c_char,
    ) -> bool;

    // Paragraph Style
    pub fn ImpellerParagraphStyleNew() -> ImpellerParagraphStyle;
    pub fn ImpellerParagraphStyleRetain(paragraph_style: ImpellerParagraphStyle);
    pub fn ImpellerParagraphStyleRelease(paragraph_style: ImpellerParagraphStyle);
    pub fn ImpellerParagraphStyleSetForeground(
        paragraph_style: ImpellerParagraphStyle,
        paint: ImpellerPaint,
    );
    pub fn ImpellerParagraphStyleSetBackground(
        paragraph_style: ImpellerParagraphStyle,
        paint: ImpellerPaint,
    );
    pub fn ImpellerParagraphStyleSetFontWeight(
        paragraph_style: ImpellerParagraphStyle,
        weight: ImpellerFontWeight,
    );
    pub fn ImpellerParagraphStyleSetFontStyle(
        paragraph_style: ImpellerParagraphStyle,
        style: ImpellerFontStyle,
    );
    pub fn ImpellerParagraphStyleSetFontFamily(
        paragraph_style: ImpellerParagraphStyle,
        family_name: *const c_char,
    );
    pub fn ImpellerParagraphStyleSetFontSize(paragraph_style: ImpellerParagraphStyle, size: f32);
    pub fn ImpellerParagraphStyleSetHeight(paragraph_style: ImpellerParagraphStyle, height: f32);
    pub fn ImpellerParagraphStyleSetTextAlignment(
        paragraph_style: ImpellerParagraphStyle,
        align: ImpellerTextAlignment,
    );
    pub fn ImpellerParagraphStyleSetTextDirection(
        paragraph_style: ImpellerParagraphStyle,
        direction: ImpellerTextDirection,
    );
    pub fn ImpellerParagraphStyleSetMaxLines(paragraph_style: ImpellerParagraphStyle, max_lines: u32);
    pub fn ImpellerParagraphStyleSetLocale(
        paragraph_style: ImpellerParagraphStyle,
        locale: *const c_char,
    );

    // Paragraph Builder
    pub fn ImpellerParagraphBuilderNew(context: ImpellerTypographyContext) -> ImpellerParagraphBuilder;
    pub fn ImpellerParagraphBuilderRetain(paragraph_builder: ImpellerParagraphBuilder);
    pub fn ImpellerParagraphBuilderRelease(paragraph_builder: ImpellerParagraphBuilder);
    pub fn ImpellerParagraphBuilderPushStyle(
        paragraph_builder: ImpellerParagraphBuilder,
        style: ImpellerParagraphStyle,
    );
    pub fn ImpellerParagraphBuilderPopStyle(paragraph_builder: ImpellerParagraphBuilder);
    pub fn ImpellerParagraphBuilderAddText(
        paragraph_builder: ImpellerParagraphBuilder,
        data: *const u8,
        length: u32,
    );
    pub fn ImpellerParagraphBuilderBuildParagraphNew(
        paragraph_builder: ImpellerParagraphBuilder,
        width: f32,
    ) -> ImpellerParagraph;

    // Paragraph
    pub fn ImpellerParagraphRetain(paragraph: ImpellerParagraph);
    pub fn ImpellerParagraphRelease(paragraph: ImpellerParagraph);
    pub fn ImpellerParagraphGetMaxWidth(paragraph: ImpellerParagraph) -> f32;
    pub fn ImpellerParagraphGetHeight(paragraph: ImpellerParagraph) -> f32;
    pub fn ImpellerParagraphGetLongestLineWidth(paragraph: ImpellerParagraph) -> f32;
    pub fn ImpellerParagraphGetMinIntrinsicWidth(paragraph: ImpellerParagraph) -> f32;
    pub fn ImpellerParagraphGetMaxIntrinsicWidth(paragraph: ImpellerParagraph) -> f32;
    pub fn ImpellerParagraphGetLineCount(paragraph: ImpellerParagraph) -> u32;

    // Display List Builder: Draw Paragraph
    pub fn ImpellerDisplayListBuilderDrawParagraph(
        builder: ImpellerDisplayListBuilder,
        paragraph: ImpellerParagraph,
        point: *const ImpellerPoint,
    );
}
