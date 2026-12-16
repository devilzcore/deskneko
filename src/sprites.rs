//! Cat sprites: the GIF is a static 256x128 spritesheet (8x4 grid of
//! 32x32 cells).
//!
//! The GIFs are embedded in the binary via `include_bytes!`, so the executable
//! runs on its own, with no asset folder beside it.

use std::io::Cursor;

/// Side of each cell in the original spritesheet.
pub const CELL: u32 = 32;
/// Grid columns / rows.
pub const COLS: u32 = 8;
pub const ROWS: u32 = 4;

/// Cell coordinate in the sheet: (column, row).
pub type Cell = (u8, u8);

/// Embedded skins: (id, display name in the menu).
pub const SKINS: [(&str, &str); 6] = [
    ("classic", "Classic"),
    ("dog", "Dog"),
    ("tora", "Tora"),
    ("maia", "Maia"),
    ("vaporwave", "Vaporwave"),
    ("pink", "Pink"),
];

pub fn skin_bytes(id: &str) -> Option<&'static [u8]> {
    Some(match id {
        "classic" => include_bytes!("../assets/deskneko-classic.gif"),
        "dog" => include_bytes!("../assets/deskneko-dog.gif"),
        "tora" => include_bytes!("../assets/deskneko-tora.gif"),
        "maia" => include_bytes!("../assets/deskneko-maia.gif"),
        "vaporwave" => include_bytes!("../assets/deskneko-vaporwave.gif"),
        "pink" => include_bytes!("../assets/deskneko-pink.gif"),
        _ => return None,
    })
}

pub fn is_skin(id: &str) -> bool {
    SKINS.iter().any(|(s, _)| *s == id)
}

/// Spritesheet animations (coordinates in 32x32 cells).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Anim {
    Idle,
    Alert,
    ScratchSelf,
    ScratchWallN,
    ScratchWallS,
    ScratchWallE,
    ScratchWallW,
    Tired,
    Sleeping,
    N,
    NE,
    E,
    SE,
    S,
    SW,
    W,
    NW,
}

use Anim::*;

impl Anim {
    pub fn cells(self) -> &'static [Cell] {
        match self {
            Idle => &[(3, 3)],
            Alert => &[(7, 3)],
            ScratchSelf => &[(5, 0), (6, 0), (7, 0)],
            ScratchWallN => &[(0, 0), (0, 1)],
            ScratchWallS => &[(7, 1), (6, 2)],
            ScratchWallE => &[(2, 2), (2, 3)],
            ScratchWallW => &[(4, 0), (4, 1)],
            Tired => &[(3, 2)],
            Sleeping => &[(2, 0), (2, 1)],
            N => &[(1, 2), (1, 3)],
            NE => &[(0, 2), (0, 3)],
            E => &[(3, 0), (3, 1)],
            SE => &[(5, 1), (5, 2)],
            S => &[(6, 3), (7, 2)],
            SW => &[(5, 3), (6, 1)],
            W => &[(4, 2), (4, 3)],
            NW => &[(1, 0), (1, 1)],
        }
    }

    pub fn cell(self, frame: u32) -> Cell {
        let cells = self.cells();
        cells[(frame as usize) % cells.len()]
    }
}

/// Decoded spritesheet (frame 0 of the GIF, straight alpha RGBA).
pub struct Sheet {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

impl Sheet {
    pub fn load(skin: &str) -> Result<Sheet, String> {
        let bytes = skin_bytes(skin).ok_or_else(|| format!("unknown skin: {skin}"))?;

        let mut opts = gif::DecodeOptions::new();
        opts.set_color_output(gif::ColorOutput::RGBA);
        let mut decoder = opts
            .read_info(Cursor::new(bytes))
            .map_err(|e| format!("invalid GIF ({skin}): {e}"))?;

        let frame = decoder
            .read_next_frame()
            .map_err(|e| format!("failed to decode GIF ({skin}): {e}"))?
            .ok_or_else(|| format!("GIF has no frames ({skin})"))?;

        let (width, height) = (frame.width as u32, frame.height as u32);
        if width < CELL * COLS || height < CELL * ROWS {
            return Err(format!(
                "spritesheet {skin} is {width}x{height}, expected at least {}x{}",
                CELL * COLS,
                CELL * ROWS
            ));
        }

        Ok(Sheet {
            width,
            height,
            rgba: frame.buffer[..].to_vec(),
        })
    }

    /// Cell with straight alpha in RGBA, unscaled. Used to build the tray
    /// icon (32bpp icons expect non-premultiplied alpha).
    pub fn cell_rgba(&self, cell: Cell) -> Vec<u8> {
        let (col, row) = (cell.0 as u32, cell.1 as u32);
        let stride = (self.width * 4) as usize;
        let mut out = vec![0u8; (CELL * CELL * 4) as usize];

        for y in 0..CELL {
            let sy = row * CELL + y;
            if sy >= self.height {
                break;
            }
            for x in 0..CELL {
                let sx = col * CELL + x;
                if sx >= self.width {
                    break;
                }
                let si = (sy as usize) * stride + (sx as usize) * 4;
                let di = ((y * CELL + x) * 4) as usize;
                out[di..di + 4].copy_from_slice(&self.rgba[si..si + 4]);
            }
        }
        out
    }

    /// Writes the given cell into `out`, scaled by `scale` (nearest
    /// neighbor) and converted to **premultiplied BGRA** — the format
    /// `UpdateLayeredWindow` requires with `AC_SRC_ALPHA`.
    ///
    /// `out` must have exactly `(CELL*scale)^2 * 4` bytes.
    pub fn blit(&self, cell: Cell, scale: f64, out: &mut [u8]) {
        let side = (CELL as f64 * scale).round().max(1.0) as u32;
        debug_assert_eq!(out.len(), (side * side * 4) as usize);

        let (col, row) = (cell.0 as u32, cell.1 as u32);
        let row_stride = (self.width * 4) as usize;
        let base_x = col * CELL;
        let base_y = row * CELL;

        for dy in 0..side {
            let sy = base_y + ((dy as f64) / scale) as u32;
            if sy >= self.height {
                continue;
            }
            let src_row = &self.rgba[(sy as usize) * row_stride..];
            let dst_row = &mut out[(dy as usize) * (side as usize) * 4..];

            for dx in 0..side {
                let sx = base_x + ((dx as f64) / scale) as u32;
                if sx >= self.width {
                    continue;
                }
                let s = &src_row[(sx as usize) * 4..][..4];
                let a = s[3] as u32;
                let d = &mut dst_row[(dx as usize) * 4..][..4];
                // premultiply: BGRA
                d[0] = ((s[2] as u32 * a) / 255) as u8;
                d[1] = ((s[1] as u32 * a) / 255) as u8;
                d[2] = ((s[0] as u32 * a) / 255) as u8;
                d[3] = a as u8;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_skins_decode() {
        for (id, _) in SKINS {
            let sheet = Sheet::load(id).unwrap_or_else(|e| panic!("{id}: {e}"));
            assert_eq!(sheet.width, 256, "{id}");
            assert_eq!(sheet.height, 128, "{id}");
        }
    }

    #[test]
    fn all_cells_fit_the_grid() {
        for anim in [
            Idle,
            Alert,
            ScratchSelf,
            ScratchWallN,
            ScratchWallS,
            ScratchWallE,
            ScratchWallW,
            Tired,
            Sleeping,
            N,
            NE,
            E,
            SE,
            S,
            SW,
            W,
            NW,
        ] {
            for (col, row) in anim.cells() {
                assert!(*col < COLS as u8, "{anim:?} column {col}");
                assert!(*row < ROWS as u8, "{anim:?} row {row}");
            }
        }
    }

    #[test]
    fn blit_produces_premultiplied_bgra_at_the_right_size() {
        let sheet = Sheet::load("classic").unwrap();
        let side = 32usize;
        let mut out = vec![0u8; side * side * 4];
        sheet.blit(Idle.cells()[0], 1.0, &mut out);

        // The cat sits in the center of the cell; the corners must be transparent.
        assert_eq!(&out[0..4], &[0, 0, 0, 0], "top-left corner");
        assert!(
            out.as_chunks::<4>().0.iter().any(|p| p[3] > 0),
            "there should be a visible pixel"
        );
        // Premultiplied: channel never greater than alpha.
        for p in out.as_chunks::<4>().0 {
            assert!(p[0] <= p[3] && p[1] <= p[3] && p[2] <= p[3]);
        }
    }

    #[test]
    fn blit_2x_scale_doubles_the_size() {
        let sheet = Sheet::load("classic").unwrap();
        let side = 64usize;
        let mut out = vec![0u8; side * side * 4];
        sheet.blit(Alert.cells()[0], 2.0, &mut out);
        assert!(out.as_chunks::<4>().0.iter().any(|p| p[3] > 0));
    }

    #[test]
    fn cell_rgba_comes_out_cell_sized_with_alpha() {
        let sheet = Sheet::load("classic").unwrap();
        let cell = sheet.cell_rgba(Idle.cells()[0]);
        assert_eq!(cell.len(), (CELL * CELL * 4) as usize);
        assert!(
            cell.as_chunks::<4>().0.iter().any(|p| p[3] > 0),
            "the icon would come out empty"
        );
        // Straight alpha: some visible pixel has RGB != 0.
        assert!(cell
            .as_chunks::<4>()
            .0
            .iter()
            .any(|p| p[3] > 0 && (p[0] > 0 || p[1] > 0 || p[2] > 0)));
    }
}
