//! diskonaut's terminal design system, on `ratatui`: the look and the reusable pieces,
//! taking plain values (rectangles, text, a few flags). It knows nothing of disks or files.
//!
//! Three levels, each built from those below: [`tokens`] (the theme), [`atoms`] (text
//! measuring, box-drawing lines that join, the too-small message), [`molecules`] (the grid
//! of boxes, a dialog box).

pub mod atoms;
pub mod molecules;
pub mod tokens;
