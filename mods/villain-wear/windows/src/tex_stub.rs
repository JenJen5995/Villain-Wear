//! No-op stub for PengVIn's `pengvin_gpu::d3d12x::texture_override` on the standalone Windows DLL.
//!
//! On Windows/Vodka, Villain Wear runs as a `winmm.dll` proxy without PengVIn's D3D12 texture
//! upload interceptor, so GPU BC7 texture-override features (iris tint, mask texture stamps, and
//! addon BC7 UV shaders) safely report disabled / no-op.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EyeScope {
    Lead,
    Global,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lead {
    Lucia,
    Jason,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EyeStyle {
    Default,
}

impl EyeStyle {
    pub fn from_u8(_v: u8) -> Self {
        EyeStyle::Default
    }
}

pub struct MaskSpec {
    pub item: u32,
    pub label: &'static str,
    pub name_hash: u64,
    pub default_stamp: Option<EyeStyle>,
}

pub const MASKS: [MaskSpec; 0] = [];

pub type Bc7PatchFn = extern "C" fn(
    rgba_ptr: *mut u8,
    w: usize,
    h: usize,
    y0: usize,
    uv_w: usize,
    uv_h: usize,
    name_hash: u64,
    user_data: usize,
);

pub fn enabled() -> bool {
    false
}

pub fn set_enabled(_on: bool) {}

pub fn set_eye_scope(_scope: EyeScope) {}

pub fn set_eye_colour(_lead: Lead, _rgb: Option<[u8; 3]>) -> bool {
    false
}

pub fn set_player_eye(_rgb: Option<[u8; 3]>) -> bool {
    false
}

pub fn private_eye_texture() -> u64 {
    0
}

pub fn register_custom_bc7(
    _name_hash: u64,
    _v_min: f32,
    _v_max: f32,
    _patch: Bc7PatchFn,
    _user_data: usize,
) {
}

pub fn bump_custom_bc7(_name_hash: u64) -> bool {
    false
}

pub fn set_mask_colours_styled(
    _name_hash: u64,
    _zones: [Option<[u8; 3]>; crate::mask_texture::ZONES],
    _eye: Option<[u8; 3]>,
    _style: EyeStyle,
) -> bool {
    false
}
