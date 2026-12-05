//! What the arrow keys do to the crop: `ReactCrop`'s `onComponentKeyDown` and
//! `onHandlerKeyDown`.

use super::contain::contain;
use super::geometry::{Crop, Handle, Limits, Size, clamp};

/// What an arrow key does to the crop as a whole: move it by `step`, held
/// inside the image.
pub(super) fn nudged(crop: Crop, key: Arrow, step: f64, image: Size) -> Crop {
    let (dx, dy) = key.delta();
    Crop {
        x: clamp(crop.x + dx * step, 0.0, image.width - crop.width),
        y: clamp(crop.y + dy * step, 0.0, image.height - crop.height),
        ..crop
    }
}

/// An arrow key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Arrow {
    Left,
    Right,
    Up,
    Down,
}

impl Arrow {
    pub(super) fn delta(self) -> (f64, f64) {
        match self {
            Self::Left => (-1.0, 0.0),
            Self::Right => (1.0, 0.0),
            Self::Up => (0.0, -1.0),
            Self::Down => (0.0, 1.0),
        }
    }
}

/// How an arrow key on a handle changes the crop, `nudgeCrop`: by how many
/// steps its left side, its top, its width and its height change. The key
/// moves the side or corner the handle is on, so on the east handle Right
/// widens and Left narrows. A handle has no answer to a key that moves none of
/// its sides, such as Up on the east handle.
fn steps(key: Arrow, ord: Handle) -> Option<[f64; 4]> {
    use Arrow::{Down, Left, Right, Up};
    use Handle::{E, N, Ne, Nw, S, Se, Sw, W};
    Some(match (key, ord) {
        (Left | Up, Nw) => [-1.0, -1.0, 1.0, 1.0],
        (Right | Down, Nw) => [1.0, 1.0, -1.0, -1.0],
        (Left, W) => [-1.0, 0.0, 1.0, 0.0],
        (Right, W) => [1.0, 0.0, -1.0, 0.0],
        (Left | Down, Sw) => [-1.0, 0.0, 1.0, 1.0],
        (Right | Up, Sw) => [1.0, 0.0, -1.0, -1.0],
        (Left | Down, Ne) => [0.0, 1.0, -1.0, -1.0],
        (Right | Up, Ne) => [0.0, -1.0, 1.0, 1.0],
        (Left, E) => [0.0, 0.0, -1.0, 0.0],
        (Right, E) => [0.0, 0.0, 1.0, 0.0],
        (Left | Up, Se) => [0.0, 0.0, -1.0, -1.0],
        (Right | Down, Se) => [0.0, 0.0, 1.0, 1.0],
        (Up, N) => [0.0, -1.0, 0.0, 1.0],
        (Down, N) => [0.0, 1.0, 0.0, -1.0],
        (Up, S) => [0.0, 0.0, 0.0, -1.0],
        (Down, S) => [0.0, 0.0, 0.0, 1.0],
        _ => return None,
    })
}

/// An arrow key on a handle, `nudgeCrop` then `containCrop`: the crop moved by
/// `step` as [`steps`] says, then held to the minimum size, to the aspect and
/// to the image.
pub(super) fn resized_by_key(
    crop: Crop,
    ord: Handle,
    key: Arrow,
    step: f64,
    limits: &Limits,
) -> Crop {
    let Some([dx, dy, dw, dh]) = steps(key, ord) else {
        return crop;
    };
    let next = Crop {
        x: crop.x + dx * step,
        y: crop.y + dy * step,
        width: crop.width + dw * step,
        height: crop.height + dh * step,
    };
    // The sizes as asked for, not as `minimum` resolves them: the crop is
    // held to them in `contain`, as `onHandlerKeyDown` does.
    contain(
        next,
        limits.aspect,
        ord,
        limits,
        (limits.min_width, limits.min_height),
    )
}
