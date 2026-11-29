//! The face the panel keeps while the pages are dark: the time, the date and
//! the readings a glance wants, on black.
//!
//! The panel is not put out: it stays lit at the lowest light the backlight
//! gives, and what glows is decided by the frame. An OLED lights exactly the
//! subpixels the buffer lights, so the face drawn here is all that is on, and
//! everything else must be black.

use crate::canvas::Canvas;
use crate::color::Rgba;
use crate::font::Fonts;

/// The black the rest of the face is: on an OLED, the pixels that are not
/// lit, which is all but a few hundred of them.
const BLACK: Rgba = Rgba::rgb(0, 0, 0);
/// The clock's ink. White, because every channel of the glass shows white
/// whatever it makes of the others: the `haotian`'s red and blue both take
/// the buffer's blue byte (see AGENT.md), and white is the one colour that
/// comes through it unchanged either way.
const INK: Rgba = Rgba::rgb(255, 255, 255);
/// The mark's ink, dimmer, so that it is not the brightest thing left on the
/// glass through the night.
const MARK: Rgba = Rgba::rgb(96, 96, 96);

/// The clock's size in dp, and how far down the screen its middle sits as a
/// share of the screen's height.
const CLOCK_DP: f32 = 64.0;
const CLOCK_AT: f32 = 0.22;
/// The mark under the clock: how far below its middle it sits, how wide it
/// is, and how thick, all in dp.
const MARK_DROP_DP: f32 = 56.0;
const MARK_WIDE_DP: f32 = 72.0;
const MARK_THICK_DP: f32 = 2.0;

/// The line of readings under the mark. Its size in dp, and how far below
/// the clock's middle it sits.
const FACTS_DP: f32 = 15.0;
const FACTS_DROP_DP: f32 = 84.0;
/// The date above the clock, its size in dp and how far above the clock's
/// middle its baseline sits.
const DATE_DP: f32 = 17.0;
const DATE_RISE_DP: f32 = 78.0;

/// What the face says beside the time: the readings a person glancing at the
/// phone wants, and nothing that has to be read closely.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Facts {
    /// The date, as the phone's locale writes it, such as `2026年11月7日`.
    pub date: String,
    /// The battery's level, as a share of a full charge, and whether it is
    /// charging.
    pub battery: Option<(u8, bool)>,
    /// The slot the recovery runs from, as its letter: `A` or `B`.
    pub slot: Option<String>,
    /// Whether the data partition is open, as the decrypt page names it.
    pub data: String,
}

impl Facts {
    /// The readings as one line, in the order they are drawn: the battery,
    /// the slot, and the data partition. A reading the phone does not give is
    /// left out, and a face with nothing to say draws no line at all.
    pub fn line(&self) -> String {
        let mut parts = Vec::new();
        if let Some((level, charging)) = self.battery {
            parts.push(if charging { format!("{level}% +") } else { format!("{level}%") });
        }
        if let Some(slot) = &self.slot {
            parts.push(slot.clone());
        }
        if !self.data.is_empty() {
            parts.push(self.data.clone());
        }
        parts.join("   ")
    }
}

/// Draw the face the panel keeps on the glass while the pages are dark: the
/// date, the time, the readings a glance wants, and a small mark under them,
/// on black.
///
/// The face stands a little to one side or the other of the middle, a
/// different place each minute, so that the same subpixels are not lit for
/// hours on end.
pub fn face(out: &mut Canvas, f: &Fonts, clock: &str, facts: &Facts, px_per_dp: f32) {
    out.clear(BLACK);
    let (w, h) = (out.w as f32, out.h as f32);
    let (cx, cy) = (w / 2.0 + drift(clock, px_per_dp), h * CLOCK_AT);
    if !facts.date.is_empty() {
        out.text_center(&f.body, &facts.date, cx, cy - DATE_RISE_DP * px_per_dp, DATE_DP * px_per_dp, MARK);
    }
    out.text_center(&f.display, clock, cx, cy, CLOCK_DP * px_per_dp, INK);
    let (wide, thick) = (MARK_WIDE_DP * px_per_dp, (MARK_THICK_DP * px_per_dp).max(1.0));
    out.fill_rect(cx - wide / 2.0, cy + MARK_DROP_DP * px_per_dp, wide, thick, MARK);
    let line = facts.line();
    if !line.is_empty() {
        out.text_center(&f.body, &line, cx, cy + FACTS_DROP_DP * px_per_dp, FACTS_DP * px_per_dp, MARK);
    }
}

/// How far, in pixels, the face stands from the middle of the screen for the
/// minute it shows: five places, a step apart, so that no subpixel of it is
/// lit for more than a few minutes together.
fn drift(clock: &str, px_per_dp: f32) -> f32 {
    const STEPS: [f32; 5] = [-16.0, -8.0, 0.0, 8.0, 16.0];
    let minute = clock.rsplit(':').next().and_then(|m| m.trim().parse::<usize>().ok());
    minute.map_or(0.0, |m| STEPS[m % STEPS.len()] * px_per_dp)
}
