//! The runner over a model of one node, written here as ONNX protobuf: the mean
//! of the three colours. It takes and gives the shapes `MODNet` does, which is
//! too large to be in this crate; the real one is compared with `main` in a
//! browser, in the PR that ships the worker.

use super::*;

/// A protobuf field that holds bytes: a string or a message.
fn field(number: u64, value: &[u8]) -> Vec<u8> {
    let mut out = varint(number << 3 | 2);
    out.extend(varint(value.len() as u64));
    out.extend(value);
    out
}

/// A protobuf field that holds a number.
fn number(field: u64, value: u64) -> Vec<u8> {
    let mut out = varint(field << 3);
    out.extend(varint(value));
    out
}

fn varint(mut value: u64) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let low = u8::try_from(value & 0x7f).unwrap_or_default();
        value >>= 7;
        if value == 0 {
            out.push(low);
            return out;
        }
        out.push(low | 0x80);
    }
}

/// `ValueInfoProto`: a named float tensor of `channels` planes of any height and width.
fn value_info(name: &str, channels: u64) -> Vec<u8> {
    let fixed = |value| field(1, &number(1, value));
    let open = |name: &str| field(1, &field(2, name.as_bytes()));
    let shape = [fixed(1), fixed(channels), open("h"), open("w")].concat();
    let float = [number(1, 1), field(2, &shape)].concat();
    [field(1, name.as_bytes()), field(2, &field(1, &float))].concat()
}

/// `ModelProto` of `y = ReduceMean(x, axes = [1])`.
fn mean_of_colours() -> Vec<u8> {
    mean(true)
}

/// The same, with the reduced axis kept (`MODNet`'s shape) or dropped.
fn mean(keep_axis: bool) -> Vec<u8> {
    let axes = [field(1, b"axes"), number(8, 1), number(20, 7)].concat();
    let keep = [
        field(1, b"keepdims"),
        number(3, u64::from(keep_axis)),
        number(20, 2),
    ]
    .concat();
    let node = [
        field(1, b"x"),
        field(2, b"y"),
        field(4, b"ReduceMean"),
        field(5, &axes),
        field(5, &keep),
    ]
    .concat();
    let graph = [
        field(1, &node),
        field(2, b"g"),
        field(11, &value_info("x", 3)),
        field(12, &value_info("y", 1)),
    ]
    .concat();
    [number(1, 7), field(7, &graph), field(8, &number(2, 13))].concat()
}

fn size(width: u32, height: u32) -> Size {
    Size { width, height }
}

fn model() -> Model {
    match Model::parse(&mean_of_colours()) {
        Ok(model) => model,
        Err(error) => unreachable!("the test's own model does not load: {error}"),
    }
}

/// Three planes of two pixels: the means are 2.0 and 3.0.
const TWO_PIXELS: [f32; 6] = [1.0, 2.0, 2.0, 3.0, 3.0, 4.0];

#[test]
fn the_planes_are_height_by_width_and_the_mask_one_value_a_pixel() {
    let mut model = model();
    assert_eq!(
        model.run(&TWO_PIXELS, size(2, 1)).ok(),
        Some(vec![2.0, 3.0])
    );
}

#[test]
fn a_plan_of_one_size_is_not_used_for_another() {
    let mut model = model();
    assert_eq!(
        model.run(&TWO_PIXELS, size(2, 1)).ok(),
        Some(vec![2.0, 3.0])
    );
    // The same pixels as one column: a plan of 2×1 would refuse the shape.
    assert_eq!(
        model.run(&TWO_PIXELS, size(1, 2)).ok(),
        Some(vec![2.0, 3.0])
    );
    assert_eq!(model.run(&[3.0; 3], size(1, 1)).ok(), Some(vec![3.0]));
}

#[test]
fn the_plan_of_the_last_size_is_kept() {
    let mut model = model();
    let first = model.plan_for(size(2, 1)).ok();
    let second = model.plan_for(size(2, 1)).ok();
    let other = model.plan_for(size(1, 2)).ok();
    let (Some(first), Some(second), Some(other)) = (first, second, other) else {
        unreachable!("the test's own model plans")
    };
    assert!(Arc::ptr_eq(&first, &second));
    assert!(!Arc::ptr_eq(&first, &other));
}

/// The count of values is the mask's, but not its shape: height by width with no
/// channel.
#[test]
fn an_output_of_another_shape_is_refused() {
    let Ok(mut model) = Model::parse(&mean(false)) else {
        unreachable!("the test's own model loads")
    };
    let refused = model
        .run(&TWO_PIXELS, size(2, 1))
        .map_err(|e| e.to_string());
    assert!(
        matches!(&refused, Err(text) if text.contains("not one value a pixel")),
        "{refused:?}"
    );
}

#[test]
fn a_tensor_of_another_length_is_refused() {
    let mut model = model();
    for (tensor, size) in [
        (&TWO_PIXELS[..5], size(2, 1)),
        (&TWO_PIXELS[..], size(3, 1)),
        (&[][..], size(0, 1)),
    ] {
        let refused = model.run(tensor, size).map_err(|e| e.to_string());
        assert!(
            matches!(&refused, Err(text) if text.contains("are not a")),
            "{refused:?}"
        );
    }
}

#[test]
fn bytes_that_are_no_model_are_a_load_error() {
    for bytes in [&b""[..], b"<!doctype html>", &mean_of_colours()[..20]] {
        let error = Model::parse(bytes).map(|_| ()).map_err(|e| e.to_string());
        assert!(
            matches!(&error, Err(text) if text.starts_with("Failed to load the model: ")),
            "{error:?}"
        );
    }
}

/// No input, as a graph of constants has, and one more than the image.
#[test]
fn a_model_that_does_not_take_one_input_is_a_load_error() {
    let opset = field(8, &number(2, 13));
    let nothing = field(7, &field(2, b"g"));
    let node = [field(1, b"x"), field(2, b"y"), field(4, b"Identity")].concat();
    let two = [
        field(1, &node),
        field(2, b"g"),
        field(11, &value_info("x", 3)),
        field(11, &value_info("z", 3)),
        field(12, &value_info("y", 3)),
    ]
    .concat();
    for (graph, count) in [(nothing, 0), (field(7, &two), 2)] {
        let bytes = [number(1, 7), graph, opset.clone()].concat();
        let error = Model::parse(&bytes).map(|_| ()).map_err(|e| e.to_string());
        assert_eq!(
            error,
            Err(format!(
                "Failed to load the model: the model takes {count} inputs, not one image"
            ))
        );
    }
}

#[test]
fn a_run_error_says_what_failed() {
    assert_eq!(
        Error::Run("why".to_owned()).to_string(),
        "Background removal failed: why"
    );
}
