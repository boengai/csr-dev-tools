//! The cases of `src/utils/canvas.spec.ts` (`planScaledDraw`, `planReadTiles`,
//! `clipToImage`) and of `canvas.dom.spec.ts`'s `readImagePixels`, with the
//! canvas swapped for a tile reader.

#[cfg(test)]
mod spec {
    use logic_resample::{
        ClippedDraw, Point, ReadError, Rect, ScaledDrawPlan, Size, Tile, clip_to_image,
        plan_read_tiles, plan_scaled_draw, read_image_pixels,
    };

    fn rect(x: f64, y: f64, width: f64, height: f64) -> Rect {
        Rect {
            x,
            y,
            width,
            height,
        }
    }

    fn size(width: u32, height: u32) -> Size {
        Size { width, height }
    }

    fn tile(x: u32, y: u32, width: u32, height: u32) -> Tile {
        Tile {
            x,
            y,
            width,
            height,
        }
    }

    fn resample_plan(x: f64, y: f64, width: u32, height: u32) -> ScaledDrawPlan {
        ScaledDrawPlan::Resample {
            position: Point { x, y },
            size: size(width, height),
        }
    }

    mod scaled_draw {
        use super::*;

        #[test]
        fn resamples_a_whole_image_reduction() {
            let plan = plan_scaled_draw(
                rect(0.0, 0.0, 1000.0, 1000.0),
                rect(0.0, 0.0, 150.0, 150.0),
                size(1000, 1000),
            );

            assert_eq!(plan, resample_plan(0.0, 0.0, 150, 150));
        }

        #[test]
        fn rounds_the_destination_edges_so_a_letterbox_stays_centred() {
            // 1000x587 into a 16px favicon: 16x9.392 at y=3.304. Edges 3.304 → 3 and
            // 12.696 → 13 give 10 rows with 3px above and below; rounding the origin
            // and the size separately gives 9 rows and an uneven 3/4 margin.
            let plan = plan_scaled_draw(
                rect(0.0, 0.0, 1000.0, 587.0),
                rect(0.0, 3.304, 16.0, 9.392),
                size(1000, 587),
            );

            assert_eq!(plan, resample_plan(0.0, 3.0, 16, 10));
        }

        #[test]
        fn resamples_when_only_one_axis_shrinks() {
            let plan = plan_scaled_draw(
                rect(0.0, 0.0, 100.0, 100.0),
                rect(0.0, 0.0, 200.0, 50.0),
                size(100, 100),
            );

            assert_eq!(plan, resample_plan(0.0, 0.0, 200, 50));
            let plan = plan_scaled_draw(
                rect(0.0, 0.0, 100.0, 100.0),
                rect(0.0, 0.0, 50.0, 200.0),
                size(100, 100),
            );
            assert_eq!(plan, resample_plan(0.0, 0.0, 50, 200));
        }

        #[test]
        fn compares_against_the_source_rect_not_the_whole_image() {
            // A 300px-wide crop drawn 300px wide is a 1:1 copy even from a larger image.
            let plan = plan_scaled_draw(
                rect(350.0, 0.0, 300.0, 300.0),
                rect(0.0, 0.0, 300.0, 300.0),
                size(1000, 300),
            );

            assert_eq!(plan, ScaledDrawPlan::DrawImage);
        }

        #[test]
        fn leaves_sources_over_2_pow_26_px_to_draw_image_rather_than_buffering_them() {
            let plan = plan_scaled_draw(
                rect(0.0, 0.0, 10000.0, 7000.0),
                rect(0.0, 0.0, 150.0, 105.0),
                size(10000, 7000),
            );

            assert_eq!(plan, ScaledDrawPlan::DrawImage);
        }

        #[test]
        fn buffers_a_source_of_exactly_2_pow_26_px() {
            let plan = plan_scaled_draw(
                rect(0.0, 0.0, 8192.0, 8192.0),
                rect(0.0, 0.0, 150.0, 150.0),
                size(8192, 8192),
            );

            assert_eq!(plan, resample_plan(0.0, 0.0, 150, 150));
        }

        #[test]
        fn leaves_the_cases_it_cannot_reduce_to_draw_image() {
            let natural = size(100, 100);
            let cases = [
                (
                    "an enlargement",
                    rect(0.0, 0.0, 100.0, 100.0),
                    rect(0.0, 0.0, 200.0, 200.0),
                ),
                (
                    "a 1:1 copy",
                    rect(0.0, 0.0, 100.0, 100.0),
                    rect(10.0, 10.0, 100.0, 100.0),
                ),
                (
                    "a zero-size source",
                    rect(0.0, 0.0, 0.0, 0.0),
                    rect(0.0, 0.0, 16.0, 16.0),
                ),
                (
                    "a NaN destination",
                    rect(0.0, 0.0, 100.0, 100.0),
                    rect(f64::NAN, 0.0, f64::NAN, 16.0),
                ),
                (
                    "an infinite destination",
                    rect(0.0, 0.0, 100.0, 100.0),
                    rect(0.0, 0.0, f64::INFINITY, 16.0),
                ),
                (
                    "a zero-height destination",
                    rect(0.0, 0.0, 100.0, 100.0),
                    rect(0.0, 0.0, 16.0, 0.0),
                ),
                (
                    "a source of zero width",
                    rect(0.0, 0.0, 0.0, 100.0),
                    rect(0.0, 0.0, 16.0, 16.0),
                ),
                (
                    "a zero-width destination",
                    rect(0.0, 0.0, 100.0, 100.0),
                    rect(0.0, 0.0, 0.0, 16.0),
                ),
                (
                    "a source of zero height",
                    rect(0.0, 0.0, 100.0, 0.0),
                    rect(0.0, 0.0, 16.0, 16.0),
                ),
                (
                    "a destination too wide for a pixel count",
                    rect(0.0, 0.0, 100.0, 100.0),
                    rect(0.0, 0.0, 1e12, 16.0),
                ),
            ];

            for (name, source, target) in cases {
                let plan = plan_scaled_draw(source, target, natural);
                assert_eq!(plan, ScaledDrawPlan::DrawImage, "{name}");
            }
        }

        #[test]
        fn leaves_a_target_whose_pixels_cannot_exist_to_draw_image() {
            // Both sides fit a `u32`; 4 bytes a pixel overflows a `u64`.
            let plan = plan_scaled_draw(
                rect(0.0, 0.0, 1e10, 10.0),
                rect(0.0, 0.0, 4_294_967_295.0, 1_073_741_824.0),
                size(100, 100),
            );

            assert_eq!(plan, ScaledDrawPlan::DrawImage);
        }

        #[test]
        fn rounds_halves_toward_positive_infinity_as_math_round_does() {
            // Math.round(-2.5) is -2, where f64::round gives -3.
            let plan = plan_scaled_draw(
                rect(0.0, 0.0, 100.0, 100.0),
                rect(-2.5, -0.5, 10.0, 10.0),
                size(100, 100),
            );

            // Edges: -2.5 → -2 and 7.5 → 8 (10 px); -0.5 → 0 and 9.5 → 10 (10 px).
            assert_eq!(plan, resample_plan(-2.0, 0.0, 10, 10));
        }

        #[test]
        fn gives_a_thin_target_one_pixel() {
            let plan = plan_scaled_draw(
                rect(0.0, 0.0, 100.0, 100.0),
                rect(0.2, 0.2, 0.2, 0.2),
                size(100, 100),
            );

            assert_eq!(plan, resample_plan(0.0, 0.0, 1, 1));
        }
    }

    mod tiles {
        use super::*;

        #[test]
        fn reads_an_image_of_up_to_4096x4096_in_one_tile() {
            assert_eq!(plan_read_tiles(size(4096, 4096)), [tile(0, 0, 4096, 4096)]);
        }

        #[test]
        fn splits_wider_images_into_columns_of_at_most_4096_px() {
            assert_eq!(
                plan_read_tiles(size(10000, 100)),
                [
                    tile(0, 0, 4096, 100),
                    tile(4096, 0, 4096, 100),
                    tile(8192, 0, 1808, 100)
                ]
            );
        }

        #[test]
        fn splits_taller_images_into_rows_of_tiles() {
            assert_eq!(
                plan_read_tiles(size(5000, 4097)),
                [
                    tile(0, 0, 4096, 4096),
                    tile(4096, 0, 904, 4096),
                    tile(0, 4096, 4096, 1),
                    tile(4096, 4096, 904, 1)
                ]
            );
        }

        #[test]
        fn covers_every_pixel_of_a_large_image_exactly_once_in_tiles_within_2_pow_24_px() {
            let tiles = plan_read_tiles(size(70000, 5000));

            assert!(tiles.iter().all(|t| t.width <= 4096 && t.height <= 4096));
            let area: u64 = tiles
                .iter()
                .map(|t| u64::from(t.width) * u64::from(t.height))
                .sum();
            assert_eq!(area, 70000 * 5000);
            let mut origins: Vec<_> = tiles.iter().map(|t| (t.x, t.y)).collect();
            origins.sort_unstable();
            origins.dedup();
            assert_eq!(origins.len(), tiles.len());
        }

        #[test]
        fn has_no_tiles_for_an_empty_image() {
            assert_eq!(plan_read_tiles(size(0, 10)), []);
            assert_eq!(plan_read_tiles(size(10, 0)), []);
        }
    }

    mod clip {
        use super::*;

        #[test]
        fn leaves_an_in_bounds_source_untouched() {
            let source = rect(10.0, 20.0, 300.0, 200.0);
            let target = rect(0.0, 0.0, 150.0, 100.0);

            let clipped = clip_to_image(source, target, size(1000, 600));

            assert_eq!(clipped, Some(ClippedDraw { source, target }));
        }

        #[test]
        fn clips_an_overhanging_source_to_the_image_and_the_target_in_proportion_like_draw_image() {
            // 1400 source px → 150 target px; the 200px overhang on each side is 150/1400*200 ≈ 21.43 target px.
            let clipped = clip_to_image(
                rect(-200.0, 0.0, 1400.0, 600.0),
                rect(0.0, 0.0, 150.0, 150.0),
                size(1000, 600),
            )
            .unwrap();

            assert_eq!(clipped.source, rect(0.0, 0.0, 1000.0, 600.0));
            assert!((clipped.target.x - 21.4286).abs() < 5e-5);
            assert!((clipped.target.width - 107.1429).abs() < 5e-5);
            assert_eq!(clipped.target.y, 0.0);
            assert_eq!(clipped.target.height, 150.0);
        }

        #[test]
        fn clips_each_edge_on_its_own() {
            // Overhangs the top and the bottom, and the right.
            let clipped = clip_to_image(
                rect(900.0, -100.0, 200.0, 800.0),
                rect(10.0, 20.0, 100.0, 80.0),
                size(1000, 600),
            )
            .unwrap();

            assert_eq!(clipped.source, rect(900.0, 0.0, 100.0, 600.0));
            assert_eq!(clipped.target, rect(10.0, 30.0, 50.0, 60.0));
        }

        #[test]
        fn keeps_an_in_bounds_source_and_target_to_the_last_bit() {
            // 49 * (1 / 49) is 0.9999999999999999, so a proportional recomputation shows.
            let source = rect(0.0, 0.0, 49.0, 49.0);
            let target = rect(3.0, 4.0, 1.0, 1.0);

            let clipped = clip_to_image(source, target, size(49, 49)).unwrap();

            assert_eq!(clipped, ClippedDraw { source, target });
            // An inner source, touching no edge, is kept the same way.
            let source = rect(7.0, 7.0, 49.0, 49.0);
            let clipped = clip_to_image(source, target, size(100, 100)).unwrap();
            assert_eq!(clipped, ClippedDraw { source, target });
        }

        /// Overhanging on one side only, with the other three edges inside the image.
        #[test]
        fn clips_an_overhang_on_one_side_alone() {
            let natural = size(100, 80);
            let target = rect(5.0, 6.0, 49.0, 49.0);
            let cases = [
                (
                    "left",
                    rect(-10.0, 10.0, 60.0, 49.0),
                    rect(0.0, 10.0, 50.0, 49.0),
                ),
                (
                    "top",
                    rect(10.0, -10.0, 49.0, 60.0),
                    rect(10.0, 0.0, 49.0, 50.0),
                ),
                (
                    "right",
                    rect(60.0, 10.0, 60.0, 49.0),
                    rect(60.0, 10.0, 40.0, 49.0),
                ),
                (
                    "bottom",
                    rect(10.0, 40.0, 49.0, 60.0),
                    rect(10.0, 40.0, 49.0, 40.0),
                ),
            ];

            for (name, source, clipped_source) in cases {
                let clipped = clip_to_image(source, target, natural).unwrap();

                assert_eq!(clipped.source, clipped_source, "{name}");
                assert!(clipped.target.width <= target.width, "{name}");
            }
        }

        #[test]
        fn clips_the_target_by_the_source_offset_and_the_clipped_length() {
            // Source (20, 30, 100x100) hangs 20px below the 110px-tall image; the target is
            // 50x50, so scale 0.5: the kept 80 rows are 40 target rows, starting at the target's top.
            let clipped = clip_to_image(
                rect(20.0, 30.0, 100.0, 100.0),
                rect(5.0, 6.0, 50.0, 50.0),
                size(100, 110),
            )
            .unwrap();

            assert_eq!(clipped.source, rect(20.0, 30.0, 80.0, 80.0));
            assert_eq!(clipped.target, rect(5.0, 6.0, 40.0, 40.0));
            // And with the left overhang: 20px off the left is 10 target px.
            let clipped = clip_to_image(
                rect(-20.0, 30.0, 100.0, 50.0),
                rect(5.0, 6.0, 50.0, 25.0),
                size(100, 110),
            )
            .unwrap();
            assert_eq!(clipped.source, rect(0.0, 30.0, 80.0, 50.0));
            assert_eq!(clipped.target, rect(15.0, 6.0, 40.0, 25.0));
        }

        #[test]
        fn returns_none_for_a_rect_with_a_nan_or_infinite_field() {
            let inside = rect(10.0, 10.0, 50.0, 50.0);
            let natural = size(100, 100);
            let nan = f64::NAN;
            let inf = f64::INFINITY;
            let bad = [
                rect(nan, 10.0, 50.0, 50.0),
                rect(10.0, nan, 50.0, 50.0),
                rect(10.0, 10.0, nan, 50.0),
                rect(10.0, 10.0, 50.0, nan),
                rect(10.0, 10.0, inf, 50.0),
                rect(10.0, 10.0, 50.0, -inf),
            ];

            for rect in bad {
                assert_eq!(clip_to_image(rect, inside, natural), None, "{rect:?}");
                assert_eq!(clip_to_image(inside, rect, natural), None, "{rect:?}");
            }
            assert!(clip_to_image(inside, inside, natural).is_some());
        }

        #[test]
        fn returns_none_when_the_source_misses_the_image() {
            let clipped = clip_to_image(
                rect(1000.0, 0.0, 50.0, 50.0),
                rect(0.0, 0.0, 50.0, 50.0),
                size(1000, 600),
            );
            assert_eq!(clipped, None);
            let clipped = clip_to_image(
                rect(0.0, 600.0, 50.0, 50.0),
                rect(0.0, 0.0, 50.0, 50.0),
                size(1000, 600),
            );
            assert_eq!(clipped, None);
            let clipped = clip_to_image(
                rect(-60.0, 0.0, 50.0, 50.0),
                rect(0.0, 0.0, 50.0, 50.0),
                size(1000, 600),
            );
            assert_eq!(clipped, None);
            let clipped = clip_to_image(
                rect(0.0, -60.0, 50.0, 50.0),
                rect(0.0, 0.0, 50.0, 50.0),
                size(1000, 600),
            );
            assert_eq!(clipped, None);
        }
    }

    mod read {
        use super::*;

        fn byte(n: u32) -> u8 {
            u8::try_from(n).unwrap()
        }

        /// `fakeImage` of canvas.dom.spec.ts: a pixel's colour encodes its coordinates;
        /// alpha is 0 or 255, and a transparent pixel reads back as 0,0,0,0.
        fn pixel(x: u32, y: u32, transparent: bool) -> [u8; 4] {
            if transparent && (x + y).is_multiple_of(7) {
                [9, 9, 9, 0]
            } else {
                [byte(x % 256), byte(x >> 8), byte(y % 256), 255]
            }
        }

        fn read_tile(t: Tile, transparent: bool) -> Vec<u8> {
            let mut data = Vec::new();
            for y in t.y..t.y + t.height {
                for x in t.x..t.x + t.width {
                    let p = pixel(x, y, transparent);
                    data.extend(if p[3] == 255 { p } else { [0; 4] });
                }
            }
            data
        }

        #[test]
        fn reads_every_pixel_into_place_transparent_pixels_included() {
            for (name, width, height, tiles) in [
                ("one tile", 100, 50, 1),
                ("two tiles side by side", 5000, 3, 2),
                ("two tiles stacked", 3, 5000, 2),
            ] {
                let mut asked = 0;

                let read = read_image_pixels(size(width, height), |t| {
                    asked += 1;
                    Ok::<_, &str>(read_tile(t, true))
                })
                .unwrap();

                assert_eq!(asked, tiles, "{name}");
                assert_eq!((read.width(), read.height()), (width, height), "{name}");
                assert!(!read.is_opaque(), "{name}");
                for y in 0..height {
                    for x in 0..width {
                        // Premultiplied: fully transparent pixels read back as 0,0,0,0.
                        let expected = if (x + y).is_multiple_of(7) {
                            [0; 4]
                        } else {
                            pixel(x, y, true)
                        };
                        let i = ((y * width + x) * 4) as usize;
                        assert_eq!(&read.rgba()[i..i + 4], &expected, "{name} ({x}, {y})");
                    }
                }
            }
        }

        #[test]
        fn premultiplies_the_semi_transparent_pixels_of_the_tiles() {
            let read = read_image_pixels(size(2, 1), |_| {
                Ok::<_, &str>(vec![200, 100, 50, 128, 1, 2, 3, 255])
            })
            .unwrap();

            assert_eq!(read.rgba(), [100, 50, 25, 128, 1, 2, 3, 255]);
        }

        #[test]
        fn reports_a_fully_opaque_multi_tile_image_as_opaque() {
            let read =
                read_image_pixels(size(5000, 2), |t| Ok::<_, &str>(read_tile(t, false))).unwrap();

            assert!(read.is_opaque());
            let last = ((5000 + 4999) * 4) as usize;
            assert_eq!(&read.rgba()[last..last + 4], &pixel(4999, 1, false));
        }

        #[test]
        fn keeps_the_buffer_of_a_single_tile_rather_than_copying_it() {
            let mut rgba = Some(vec![7_u8; 100 * 50 * 4]);
            let address = rgba.as_ref().map(Vec::as_ptr);

            let read =
                read_image_pixels(size(100, 50), |_| Ok::<_, &str>(rgba.take().unwrap())).unwrap();

            assert_eq!(Some(read.rgba().as_ptr()), address);
        }

        #[test]
        fn refuses_an_image_too_large_to_exist_before_reading_a_tile() {
            let mut asked = false;

            let error = read_image_pixels(size(u32::MAX, u32::MAX), |_| {
                asked = true;
                Ok::<_, &str>(Vec::new())
            })
            .unwrap_err();

            assert_eq!(error, ReadError::TooLarge);
            assert_eq!(error.to_string(), "The image is too large to read");
            assert!(!asked);
        }

        #[test]
        fn reads_4096_pixels_in_one_tile_and_4097_in_two() {
            for (width, tiles) in [(4096, 1), (4097, 2)] {
                let mut asked = 0;

                let read = read_image_pixels(size(width, 1), |t| {
                    asked += 1;
                    Ok::<_, &str>(read_tile(t, false))
                })
                .unwrap();

                assert_eq!(asked, tiles, "{width}");
                assert_eq!(read.rgba().len(), width as usize * 4, "{width}");
            }
            let mut asked = 0;
            read_image_pixels(size(1, 4097), |t| {
                asked += 1;
                Ok::<_, &str>(read_tile(t, false))
            })
            .unwrap();
            assert_eq!(asked, 2);
        }

        #[test]
        fn cannot_read_an_empty_image() {
            let error = read_image_pixels(size(0, 4), |_| Ok::<_, &str>(Vec::new())).unwrap_err();

            assert_eq!(error, ReadError::Empty);
            assert_eq!(error.to_string(), "Cannot read an empty image");
        }

        #[test]
        fn passes_on_the_readers_failure() {
            let error =
                read_image_pixels(size(2, 2), |_| Err::<Vec<u8>, _>("no canvas")).unwrap_err();

            assert_eq!(error, ReadError::Tile("no canvas"));
            assert_eq!(error.to_string(), "no canvas");
        }

        #[test]
        fn refuses_a_tile_of_the_wrong_length() {
            let error = read_image_pixels(size(2, 2), |_| Ok::<_, &str>(vec![0; 15])).unwrap_err();
            assert_eq!(error, ReadError::TileSize(tile(0, 0, 2, 2)));
            assert_eq!(
                error.to_string(),
                "The 2x2 tile at (0, 0) did not hold its pixels"
            );

            let error = read_image_pixels(size(5000, 1), |t| {
                Ok::<_, &str>(vec![0; if t.x == 0 { 4096 * 4 } else { 1 }])
            })
            .unwrap_err();
            assert_eq!(error, ReadError::TileSize(tile(4096, 0, 904, 1)));
        }
    }
}
