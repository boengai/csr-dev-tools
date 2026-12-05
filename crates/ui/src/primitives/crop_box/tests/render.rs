//! What the box draws for a crop, and for the aspect it is held to.

use dioxus::core::{AttributeValue, Mutation};
use dioxus::prelude::*;

use super::super::{Crop, CropBox};

#[derive(Clone, Copy, PartialEq)]
struct Case {
    crop: Option<Crop>,
    aspect: Option<f64>,
}

fn show(case: Case) -> Vec<(String, Option<&'static str>, String)> {
    fn app(case: Case) -> Element {
        rsx! {
            CropBox {
                src: "blob:x",
                alt: "Crop preview",
                crop: case.crop,
                aspect: case.aspect,
                min_width: 10.0,
                min_height: 10.0,
                on_change: |_| {},
                on_complete: |_| {},
                on_resize: |_| {},
            }
        }
    }
    VirtualDom::new_with_props(app, case)
        .rebuild_to_vec()
        .edits
        .into_iter()
        .filter_map(|edit| match edit {
            Mutation::SetAttribute {
                name,
                ns,
                value: AttributeValue::Text(value),
                ..
            } => Some((name.to_owned(), ns, value)),
            _ => None,
        })
        .collect()
}

fn values(drawn: &[(String, Option<&'static str>, String)], name: &str) -> Vec<String> {
    drawn
        .iter()
        .filter(|(set, _, _)| set == name)
        .map(|(_, _, value)| value.clone())
        .collect()
}

const CROP: Crop = Crop {
    x: 5.0,
    y: 6.0,
    width: 70.0,
    height: 40.0,
};

#[test]
fn the_image_is_named_by_its_alt() {
    let drawn = show(Case {
        crop: None,
        aspect: None,
    });
    assert_eq!(values(&drawn, "alt"), ["Crop preview"]);
    assert_eq!(values(&drawn, "src"), ["blob:x"]);
}

/// The crop's group and the dim are the two things placed with a `top`.
#[test]
fn nothing_is_placed_until_there_is_a_crop_to_draw() {
    let none = show(Case {
        crop: None,
        aspect: None,
    });
    assert!(values(&none, "top").is_empty(), "{none:?}");
    let empty = show(Case {
        crop: Some(Crop::default()),
        aspect: None,
    });
    assert!(values(&empty, "top").is_empty(), "a zero crop is not drawn");
}

/// A handle's name varies, so it is set as an attribute; the group's, the
/// roles and the tab stops never vary and live in the template.
#[test]
fn a_free_crop_has_eight_named_handles() {
    let drawn = show(Case {
        crop: Some(CROP),
        aspect: None,
    });
    let labels = values(&drawn, "aria-label");
    assert_eq!(labels.len(), 8, "{labels:?}");
    assert!(labels.contains(&"Use the arrow keys to move the north west drag handle to change the crop selection area".to_owned()));
    assert!(labels.contains(&"Use the up and down arrow keys to move the east drag handle to change the crop selection area".to_owned()));
}

#[test]
fn a_fixed_aspect_has_the_four_corner_handles_only() {
    let drawn = show(Case {
        crop: Some(CROP),
        aspect: Some(1.0),
    });
    let labels = values(&drawn, "aria-label");
    assert_eq!(labels.len(), 4, "{labels:?}");
    assert!(labels.iter().all(|label| !label.contains("up and down")));
}

#[test]
fn the_crop_is_placed_in_pixels_of_the_image() {
    let drawn = show(Case {
        crop: Some(CROP),
        aspect: None,
    });
    assert!(
        values(&drawn, "top").contains(&"6px".to_owned()),
        "{drawn:?}"
    );
    assert!(values(&drawn, "left").contains(&"5px".to_owned()));
    assert!(values(&drawn, "width").contains(&"70px".to_owned()));
    assert!(values(&drawn, "height").contains(&"40px".to_owned()));
}
