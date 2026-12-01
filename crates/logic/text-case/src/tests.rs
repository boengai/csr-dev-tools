//! Every case in `main`'s `src/utils/text-case.spec.ts`, with its input and
//! its answer.

use super::*;

#[test]
fn camel_case_converts_space_separated_words() {
    assert_eq!(camel_case("hello world test"), "helloWorldTest");
}

#[test]
fn camel_case_converts_snake_case() {
    assert_eq!(camel_case("hello_world_test"), "helloWorldTest");
}

#[test]
fn camel_case_converts_kebab_case() {
    assert_eq!(camel_case("hello-world-test"), "helloWorldTest");
}

#[test]
fn camel_case_converts_pascal_case() {
    assert_eq!(camel_case("HelloWorldTest"), "helloWorldTest");
}

#[test]
fn camel_case_is_empty_for_no_words() {
    assert_eq!(camel_case(""), "");
}

#[test]
fn a_letter_to_digit_change_splits_words() {
    assert_eq!(camel_case("hello2World"), "hello2World");
    assert_eq!(snake_case("test123value"), "test_123_value");
}

#[test]
fn a_digit_to_letter_change_splits_words() {
    assert_eq!(pascal_case("2fast2furious"), "2Fast2Furious");
    assert_eq!(kebab_case("v2release"), "v-2-release");
}

#[test]
fn pascal_case_converts_space_separated_words() {
    assert_eq!(pascal_case("hello world test"), "HelloWorldTest");
}

#[test]
fn pascal_case_converts_camel_case() {
    assert_eq!(pascal_case("helloWorldTest"), "HelloWorldTest");
}

#[test]
fn snake_case_converts_space_separated_words() {
    assert_eq!(snake_case("hello world test"), "hello_world_test");
}

#[test]
fn snake_case_converts_camel_case() {
    assert_eq!(snake_case("helloWorldTest"), "hello_world_test");
}

#[test]
fn kebab_case_converts_space_separated_words() {
    assert_eq!(kebab_case("hello world test"), "hello-world-test");
}

#[test]
fn constant_case_converts_space_separated_words() {
    assert_eq!(constant_case("hello world test"), "HELLO_WORLD_TEST");
}

#[test]
fn title_case_converts_space_separated_words() {
    assert_eq!(title_case("hello world test"), "Hello World Test");
}

#[test]
fn upper_case_converts_space_separated_words() {
    assert_eq!(upper_case("hello world test"), "HELLO WORLD TEST");
}

#[test]
fn lower_case_converts_space_separated_words() {
    assert_eq!(lower_case("HELLO WORLD"), "hello world");
}

#[test]
fn sentence_case_capitalizes_the_first_word_only() {
    assert_eq!(sentence_case("hello world test"), "Hello world test");
}

#[test]
fn sentence_case_is_empty_for_no_words() {
    assert_eq!(sentence_case(""), "");
}

#[test]
fn dot_case_converts_space_separated_words() {
    assert_eq!(dot_case("hello world test"), "hello.world.test");
}

#[test]
fn path_case_converts_space_separated_words() {
    assert_eq!(path_case("hello world test"), "hello/world/test");
}

#[test]
fn path_case_converts_dot_case() {
    assert_eq!(path_case("hello.world.test"), "hello/world/test");
}
