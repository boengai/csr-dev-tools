//! `createScaledDrawer` for a whole image (`WholeDrawer`): which draws it
//! leaves to the browser, which it resamples, and that it reads the image once.

#[cfg(test)]
mod spec {
    use logic_resample::{
        DrawError, ReadError, Rect, ResampleError, RgbaPixels, Size, Tile, WholeDraw, WholeDrawer,
        resample_rgba,
    };

    fn rect(x: f64, y: f64, width: f64, height: f64) -> Rect {
        Rect {
            x,
            y,
            width,
            height,
        }
    }

    /// An image whose every pixel is its own: red is x, green is y.
    fn gradient(width: u32, height: u32) -> Vec<u8> {
        (0..height)
            .flat_map(|y| (0..width).flat_map(move |x| [(x % 251) as u8, (y % 251) as u8, 7, 255]))
            .collect()
    }

    /// Reads a tile out of `rgba`, an image `width` pixels wide.
    fn read_from(rgba: &[u8], width: u32, tile: Tile) -> Vec<u8> {
        let mut bytes = Vec::new();
        for row in tile.y..tile.y + tile.height {
            let start = (row as usize * width as usize + tile.x as usize) * 4;
            bytes.extend_from_slice(&rgba[start..start + tile.width as usize * 4]);
        }
        bytes
    }

    #[test]
    fn an_enlargement_is_left_to_the_browser_and_reads_nothing() {
        let mut drawer = WholeDrawer::new(
            Size {
                width: 8,
                height: 8,
            },
            2.0,
        );
        let drawn = drawer.draw(rect(0.0, 0.0, 16.0, 16.0), |_| -> Result<_, String> {
            Err("nothing is read".to_owned())
        });
        assert_eq!(drawn, Ok(WholeDraw::Image));
    }

    #[test]
    fn a_target_with_no_size_is_left_to_the_browser() {
        let mut drawer = WholeDrawer::new(
            Size {
                width: 8,
                height: 8,
            },
            2.0,
        );
        let drawn = drawer.draw(rect(0.0, 0.0, 0.0, 4.0), |_| -> Result<_, String> {
            Err("nothing is read".to_owned())
        });
        assert_eq!(drawn, Ok(WholeDraw::Image));
    }

    #[test]
    fn a_reduction_is_resampled_and_painted_where_it_lands() {
        let rgba = gradient(40, 30);
        let mut drawer = WholeDrawer::new(
            Size {
                width: 40,
                height: 30,
            },
            2.0,
        );
        let drawn = drawer
            .draw(rect(3.0, 5.0, 20.0, 15.0), |tile| -> Result<_, String> {
                Ok(read_from(&rgba, 40, tile))
            })
            .unwrap();
        let source = RgbaPixels::new(40, 30, rgba).unwrap();
        let whole = rect(0.0, 0.0, 40.0, 30.0);
        let options = || logic_resample::ResampleOptions {
            reducing_gap: Some(2.0),
            reduce_cache: None,
        };
        let expected = resample_rgba(&source, whole, 20, 15, options()).unwrap();
        assert_eq!(
            drawn,
            WholeDraw::Pixels {
                pixels: expected,
                x: 3.0,
                y: 5.0
            }
        );
    }

    #[test]
    fn the_edges_are_rounded_not_the_origin_and_size() {
        let rgba = gradient(40, 40);
        let mut drawer = WholeDrawer::new(
            Size {
                width: 40,
                height: 40,
            },
            2.0,
        );
        // 2.6..12.4 rounds to 3..12: nine pixels from 3.
        let drawn = drawer
            .draw(rect(2.6, 2.6, 9.8, 9.8), |tile| -> Result<_, String> {
                Ok(read_from(&rgba, 40, tile))
            })
            .unwrap();
        let WholeDraw::Pixels { pixels, x, y } = drawn else {
            unreachable!("a reduction is resampled")
        };
        assert_eq!((pixels.width(), pixels.height(), x, y), (9, 9, 3.0, 3.0));
    }

    #[test]
    fn the_image_is_read_once_for_every_size() {
        let rgba = gradient(64, 64);
        let mut reads = 0;
        let mut drawer = WholeDrawer::new(
            Size {
                width: 64,
                height: 64,
            },
            2.0,
        );
        for side in [16.0, 32.0, 48.0] {
            let drawn = drawer.draw(rect(0.0, 0.0, side, side), |tile| -> Result<_, String> {
                reads += 1;
                Ok(read_from(&rgba, 64, tile))
            });
            assert!(matches!(drawn, Ok(WholeDraw::Pixels { .. })));
        }
        assert_eq!(reads, 1);
    }

    #[test]
    fn an_image_past_a_tile_is_read_in_tiles() {
        let rgba = gradient(4100, 3);
        let mut tiles = Vec::new();
        let mut drawer = WholeDrawer::new(
            Size {
                width: 4100,
                height: 3,
            },
            2.0,
        );
        let drawn = drawer
            .draw(rect(0.0, 0.0, 41.0, 1.0), |tile| -> Result<_, String> {
                tiles.push(tile);
                Ok(read_from(&rgba, 4100, tile))
            })
            .unwrap();
        assert_eq!(
            tiles,
            [
                Tile {
                    x: 0,
                    y: 0,
                    width: 4096,
                    height: 3
                },
                Tile {
                    x: 4096,
                    y: 0,
                    width: 4,
                    height: 3
                },
            ]
        );
        assert!(matches!(drawn, WholeDraw::Pixels { .. }));
    }

    #[test]
    fn a_tile_that_would_not_read_is_why_there_is_no_draw() {
        let mut drawer = WholeDrawer::new(
            Size {
                width: 8,
                height: 8,
            },
            2.0,
        );
        let drawn = drawer.draw(rect(0.0, 0.0, 4.0, 4.0), |_| Err("tainted".to_owned()));
        assert_eq!(
            drawn,
            Err(DrawError::Read(ReadError::Tile("tainted".to_owned())))
        );
        assert_eq!(drawn.unwrap_err().to_string(), "tainted");
    }

    /// A failed read is tried again by the next draw, not remembered as a read.
    #[test]
    fn a_failed_read_is_tried_again() {
        let rgba = gradient(8, 8);
        let mut drawer = WholeDrawer::new(
            Size {
                width: 8,
                height: 8,
            },
            2.0,
        );
        assert!(
            drawer
                .draw(rect(0.0, 0.0, 4.0, 4.0), |_| Err("tainted".to_owned()))
                .is_err()
        );
        let drawn = drawer.draw(rect(0.0, 0.0, 4.0, 4.0), |tile| -> Result<_, String> {
            Ok(read_from(&rgba, 8, tile))
        });
        assert!(matches!(drawn, Ok(WholeDraw::Pixels { .. })));
    }

    #[test]
    fn a_tile_of_the_wrong_length_is_refused() {
        let mut drawer = WholeDrawer::new(
            Size {
                width: 8,
                height: 8,
            },
            2.0,
        );
        let drawn = drawer.draw(rect(0.0, 0.0, 4.0, 4.0), |_| -> Result<_, String> {
            Ok(vec![0; 12])
        });
        assert_eq!(
            drawn,
            Err(DrawError::Read(ReadError::TileSize(Tile {
                x: 0,
                y: 0,
                width: 8,
                height: 8
            })))
        );
        assert_eq!(
            drawn.unwrap_err().to_string(),
            "The 8x8 tile at (0, 0) did not hold its pixels"
        );
    }

    #[test]
    fn a_reducing_gap_below_one_is_refused_with_main_s_words() {
        let rgba = gradient(8, 8);
        let mut drawer = WholeDrawer::new(
            Size {
                width: 8,
                height: 8,
            },
            0.5,
        );
        let drawn = drawer.draw(rect(0.0, 0.0, 4.0, 4.0), |tile| -> Result<_, String> {
            Ok(read_from(&rgba, 8, tile))
        });
        assert_eq!(
            drawn,
            Err(DrawError::Resample(ResampleError::InvalidReducingGap))
        );
        assert_eq!(
            drawn.unwrap_err().to_string(),
            "Invalid reducing gap: it must be 1 or greater"
        );
    }
}
