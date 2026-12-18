//! The one way in: the upload area that fills the dialog until a file is
//! added, and the picker button that sits in it and under the input
//! (`docs/ux/file-processor.md`). `main`'s `FileUploadArea` and `UploadInput`.

use dioxus::prelude::*;
use platform::ElementRef;
use platform::file::FileRef;
use platform::file_input;

use crate::components::button::Button;
use crate::components::icons::UploadIcon;

/// "a" or "an" before a noun: `main`'s `withArticle`.
fn article(noun: &str) -> &'static str {
    if noun.starts_with(['a', 'e', 'i', 'o', 'u', 'A', 'E', 'I', 'O', 'U']) {
        "an"
    } else {
        "a"
    }
}

/// A button that opens the file picker of a hidden `<input type="file">`, and
/// hands the files picked to `on_files`. The input is emptied after a pick, so
/// that picking the same file again is a pick again. `main`'s `UploadInput`.
/// With `multiple` the picker takes several files at once. `on_open` is called
/// as the button opens the picker, which is the moment to start what the files
/// will need: the person takes a while to choose.
#[component]
pub fn Picker(
    label: String,
    name: String,
    accept: &'static str,
    #[props(default)] multiple: bool,
    on_open: Option<Callback<()>>,
    on_files: Callback<Vec<FileRef>>,
) -> Element {
    let mut input = use_signal(|| None::<ElementRef>);
    let open = move |()| {
        if let Some(on_open) = on_open {
            on_open.call(());
        }
        if let Some(input) = input.peek().as_ref() {
            // Without a browser there is no picker to open.
            drop(file_input::open(input));
        }
    };
    let picked = move |event: FormEvent| {
        let files = FileRef::from_change(&event);
        if files.is_empty() {
            return;
        }
        on_files.call(files);
        if let Some(input) = input.peek().as_ref() {
            drop(file_input::clear(input));
        }
    };
    rsx! {
        div { class: "relative w-full",
            input {
                class: "hidden",
                r#type: "file",
                accept,
                multiple,
                name,
                onmounted: move |event| input.set(ElementRef::from_mounted(&event).ok()),
                onchange: picked,
            }
            Button {
                block: true,
                icon: rsx! {
                    UploadIcon {}
                },
                on_click: open,
                "{label}"
            }
        }
    }
}

/// The empty state of a File Processor: it takes a pick or a drop, and hands
/// the files to `on_files`, which holds both to the Tool's `accept`. A Tool of
/// several files gives the `plural` of its noun, which the area then asks for
/// ("Drop images here"), and it takes more than one file.
#[component]
pub fn UploadArea(
    label: &'static str,
    noun: &'static str,
    plural: Option<&'static str>,
    accept: &'static str,
    on_files: Callback<Vec<FileRef>>,
) -> Element {
    // Moving onto a child fires `dragleave` on the parent, and `dragenter` on
    // the child: the area is dragged over while the enters outnumber the leaves.
    let mut depth = use_signal(|| 0_u32);
    let drop_files = move |event: DragEvent| {
        event.prevent_default();
        depth.set(0);
        let files = FileRef::from_drop(&event);
        if !files.is_empty() {
            on_files.call(files);
        }
    };
    rsx! {
        // A drop target for pointer users; the picker button inside is the
        // keyboard path.
        section {
            class: "flex min-h-60 grow flex-col items-center justify-center gap-4 rounded-card border-2 border-dashed border-gray-700 p-6 transition-colors data-dragging:border-primary data-dragging:bg-gray-800/50",
            "aria-label": "Upload area",
            "data-dragging": (depth() > 0).then_some(""),
            "data-slot": "upload-area",
            ondragenter: move |event| {
                event.prevent_default();
                depth += 1;
            },
            ondragover: move |event| event.prevent_default(),
            ondragleave: move |_| depth.set(depth().saturating_sub(1)),
            ondrop: drop_files,
            span { "aria-hidden": "true", class: "text-gray-500",
                UploadIcon { size: 32 }
            }
            p { class: "text-center text-body-sm text-gray-400",
                if let Some(plural) = plural {
                    "Drop {plural} here, or"
                } else {
                    "Drop {article(noun)} {noun} here, or"
                }
            }
            div { class: "w-full tablet:w-96",
                Picker {
                    label: label.to_owned(),
                    name: plural.unwrap_or(noun).to_owned(),
                    accept,
                    multiple: plural.is_some(),
                    on_files,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_noun_that_starts_with_a_vowel_takes_an() {
        assert_eq!(article("image"), "an");
        assert_eq!(article("Icon"), "an");
        assert_eq!(article("file"), "a");
    }
}
