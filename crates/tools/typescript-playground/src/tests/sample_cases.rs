//! The document the editor opens with.

use crate::sample::SAMPLE_CODE;

/// `main`'s `SAMPLE_CODE`: its template literal, with the escapes written out
/// (a plain backtick and a plain dollar-brace), ends with one newline.
#[test]
fn the_sample_is_main_s_template_literal() {
    assert!(SAMPLE_CODE.starts_with("type User = {\n  name: string\n"));
    assert!(SAMPLE_CODE.contains("return `Hello, ${user.name}! You are ${user.age} years old.`\n"));
    assert!(SAMPLE_CODE.contains("  { name: 'Bob', age: 25, email: 'bob@example.com' },\n]\n"));
    assert!(SAMPLE_CODE.ends_with("const messages = users.map(greet)\nconsole.log(messages)\n"));
    assert_eq!(SAMPLE_CODE.lines().count(), 17);
}
