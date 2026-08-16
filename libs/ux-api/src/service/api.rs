use std::hash::{Hash, Hasher};

//////////////// IPC APIs
#[cfg_attr(feature = "derive-rkyv", derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize))]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]

pub struct Gid {
    /// a 128-bit random identifier for graphical objects
    gid: [u32; 4],
}
impl Gid {
    pub fn new(id: [u32; 4]) -> Self { Gid { gid: id } }

    pub fn gid(&self) -> [u32; 4] { self.gid }

    pub fn dummy() -> Self { Gid { gid: [0xdead, 0xbeef, 0xdead, 0xbeef] } }
}
impl Hash for Gid {
    fn hash<H>(&self, state: &mut H)
    where
        H: Hasher,
    {
        Hash::hash(&self.gid[..], state);
    }
}

pub const SERVER_NAME_GFX: &str = "_Graphics_";

#[derive(Debug, num_derive::FromPrimitive, num_derive::ToPrimitive)]
pub enum GfxOpcode {
    /// Flush the buffer to the screen
    Flush,

    /// Clear the buffer to "light" colored pixels
    Clear,

    /// Draw a line at the specified area
    Line, //(Line),

    /// Draw a rectangle or square at the specified coordinates
    Rectangle, //(Rectangle),

    /// Draw a rounded rectangle
    RoundedRectangle, //(RoundedRectangle),

    /// Paint a Bitmap Tile
    #[cfg(feature = "ditherpunk")]
    Tile,

    /// Draw a circle with a specified radius
    Circle, //(Circle),

    /// Retrieve the X and Y dimensions of the screen
    ScreenSize,

    /// gets info about the current glyph to assist with layout
    QueryGlyphProps, //(GlyphStyle),

    /// draws a textview
    DrawTextView, //(TextView),

    /// draws an object that requires clipping
    DrawClipObject, //(ClipObject),
    DrawClipObjectList,

    /// draws the sleep screen; assumes requests are vetted by GAM/xous-names
    DrawSleepScreen,

    /// permanently turns on the Devboot mark
    Devboot,

    /// bulk read for signature verifications
    BulkReadFonts,
    RestartBulkRead,

    /// sling the framebuffer into and out of the suspend/resume area, abusing this
    /// to help accelerate redraws between modal swaps.
    Stash,
    Pop,

    /// generates a test pattern
    TestPattern,

    /// SuspendResume callback
    #[cfg(not(feature = "bao1x"))]
    SuspendResume,

    /// draw the boot logo (for continuity as apps initialize)
    DrawBootLogo,

    /// Handle Camera IRQs
    CamIrq,

    /// V2 API for claiming ownership of screen for modal operation
    AcquireModal,
    ReleaseModal,
    /// V2 API for fast drawing of multiple objects
    UnclippedObjectList,
    /// V2 API for getting filtered keyboard events
    FilteredKeyboardListener,
    RenderQr,

    #[cfg(feature = "board-baosec")]
    AcquireQr,
    KeyPress,
    #[cfg(feature = "board-baosec")]
    PowerDown,
    #[cfg(feature = "board-baosec")]
    PowerUp,
    #[cfg(feature = "board-baosec")]
    /// This call is specific and highly optimized to the display on Baosec
    BaosecBitmap,
    #[cfg(feature = "board-baosec")]
    /// This call is specific and highly optimized to the display on Baosec
    BaosecBitmapDiffuse,
    #[cfg(feature = "board-baosec")]
    Brightness,
    #[cfg(feature = "board-baosec")]
    FlipScreen,
    /// This is used to toggle DryRun mode. The purpose of this mode is to
    /// warm up UI routines from swap memory to improve UI latency.
    #[cfg(feature = "board-baosec")]
    DryRun,

    /// Return the 128x128 1bpp framebuffer exactly as displayed, 2048 bytes.
    /// The camera path already thresholds each frame and blits it to the panel
    /// (see bao-video blit_to_display), so this hands back work already done
    /// rather than re-processing the raw 256x240 sensor frame. The layout is
    /// bit-identical to the badge's compiled-in [u32; 512] bitmaps, so callers
    /// can store and re-render it through the existing bitmap path.
    #[cfg(feature = "board-baosec")]
    AcquireFrame,

    /// Gutter for invalid calls
    InvalidCall,

    Quit,
}


// GfxOpcode is a cross-process wire contract: dc34-vault sends these numbers to the
// graphics server (bao-video). Unlike VaultOp, which src/vault_api.rs pins deliberately,
// nothing enforced the numbering here.
//
// It is the more fragile of the two, for a reason that is easy to miss: the variants carry
// *implicit* discriminants and ten of them are #[cfg]-gated, so the numbering is a function
// of the enabled feature set rather than of declaration order alone. Building the app and
// the graphics server with different features silently renumbers every opcode after the
// first divergence. That is survivable today only because `cargo xtask baosec-lite` builds
// both from one tree with one feature set.
//
// These assertions pin the numbering for the badge's feature combination. Append new
// variants before the InvalidCall gutter and add a line here; never insert.
#[cfg(all(feature = "board-baosec", not(feature = "ditherpunk")))]
mod wire_contract {
    use super::GfxOpcode;
    // NOTE: `bao1x` is NOT a feature of this crate, so `#[cfg(not(feature = "bao1x"))]`
    // above is always TRUE here and SuspendResume IS part of the enum - even though the
    // badge is a bao1x board. Gating these assertions on a feature this crate does not
    // define silently compiles them out, which is exactly how a first attempt at this
    // block passed while asserting wrong values.
    const _: () = assert!(GfxOpcode::Flush as isize == 0);
    const _: () = assert!(GfxOpcode::DrawTextView as isize == 8);
    const _: () = assert!(GfxOpcode::TestPattern as isize == 17);
    const _: () = assert!(GfxOpcode::SuspendResume as isize == 18);
    const _: () = assert!(GfxOpcode::DrawBootLogo as isize == 19);
    const _: () = assert!(GfxOpcode::CamIrq as isize == 20);
    const _: () = assert!(GfxOpcode::RenderQr as isize == 25);
    const _: () = assert!(GfxOpcode::AcquireQr as isize == 26);
    const _: () = assert!(GfxOpcode::KeyPress as isize == 27);
    const _: () = assert!(GfxOpcode::BaosecBitmap as isize == 30);
    const _: () = assert!(GfxOpcode::Brightness as isize == 32);
    const _: () = assert!(GfxOpcode::FlipScreen as isize == 33);
    const _: () = assert!(GfxOpcode::DryRun as isize == 34);
    const _: () = assert!(GfxOpcode::AcquireFrame as isize == 35);
    const _: () = assert!(GfxOpcode::InvalidCall as isize == 36);
    const _: () = assert!(GfxOpcode::Quit as isize == 37);
}

/// A capture of the 128x128 1bpp panel framebuffer, as displayed.
///
/// The camera path already thresholds each frame and blits it to the panel, so this returns
/// work already done rather than reprocessing the 256x240 sensor frame. The layout matches
/// the badge's compiled-in `[u32; 512]` bitmaps exactly, so a capture can be stored and
/// re-rendered through the existing bitmap path with no conversion.
#[derive(Debug, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone)]
pub struct FrameCapture {
    pub ok: bool,
    pub bits: [u32; 512],
}
impl Default for FrameCapture {
    fn default() -> Self { FrameCapture { ok: false, bits: [0u32; 512] } }
}

#[derive(Debug, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone)]
pub struct TokenClaim {
    pub token: Option<[u32; 4]>,
    pub name: String,
}

/// the buffer length of this equal to the internal length passed by the
/// engine-sha512 implementation times 2 (a small amount of overhead is required
/// out of an even 4096 page for bookkeeping). We could make this a neat power of 2,
/// but then you'd end up doing an extra memory message for the overhead bits that
/// are left over.
#[derive(Debug, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Copy, Clone)]
pub struct BulkRead {
    pub buf: [u8; 7936],
    pub from_offset: u32,
    pub len: u32, // used to return the length read out of the font map
}
impl BulkRead {
    pub fn default() -> BulkRead { BulkRead { buf: [0; 7936], from_offset: 0, len: 7936 } }
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
pub struct QrAcquisition {
    pub content: Option<String>,
    pub meta: Option<String>,
    /// Which key ended the scan, when it ended by a key press rather than a decode.
    ///
    /// The application is blocked inside this call for its whole duration, so it cannot
    /// observe the buttons itself; without this it cannot tell "user aborted" from "user
    /// asked for something", and a capture button during camera preview is impossible.
    pub abort_key: Option<char>,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
pub struct QrRender {
    pub width: usize,
    pub top_left: crate::minigfx::Point,
    pub modules: Vec<bool>,
    /// Pixels to scale the code into. 0 means "the whole window", which is what it always did.
    /// A caller that draws anything else on the screen needs this: the code is sized from the
    /// window width and drawn square, so on a square panel it otherwise fills the display and
    /// whatever is drawn afterwards lands on top of the modules.
    pub fit_px: usize,
}

// this structure is used to register a keyboard listener.
#[derive(Debug, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone)]
pub struct KeyboardRegistration {
    pub server_name: String,
    pub listener_op_id: usize,
}

#[cfg(feature = "board-baosec")]
#[derive(Debug, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone)]
pub struct BaosecBitmap {
    // exactly enough for a 128x128 black and white display = 2048 bytes
    pub bits: [u32; 512],
    // top left corner of the bitmap
    pub top_left: crate::minigfx::Point,
    // bounding box of the bitmap - if we want only a portion of the bitmap to be drawn
    pub bounding_box: crate::minigfx::Rectangle,
}
