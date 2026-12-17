//! What `main`'s `OgPreview.tsx` and its journey (`e2e/data-tools.spec.ts`) do
//! with the five fields.

use logic_og_preview::meta_tags;

use super::*;

#[test]
fn a_new_form_has_every_field_empty() {
    assert_eq!(Form::default().config(), &Config::default());
    assert_eq!(meta_tags(Form::default().config()), "");
}

#[test]
fn each_field_sets_its_own_part_of_the_config_and_no_other() {
    let fields = [
        Field::Title,
        Field::Description,
        Field::Image,
        Field::SiteName,
        Field::Url,
    ];
    for field in fields {
        let mut form = Form::default();
        form.type_into(field, "x".to_owned());
        let config = form.config();
        let held = [
            &config.title,
            &config.description,
            &config.image,
            &config.site_name,
            &config.url,
        ];
        for (other, text) in fields.into_iter().zip(held) {
            assert_eq!(text == "x", other == field, "{field:?} set {other:?}");
        }
    }
}

#[test]
fn typing_replaces_what_the_field_held_and_empties_it_again() {
    let mut form = Form::default();
    form.type_into(Field::Title, "My Test Page".to_owned());
    form.type_into(Field::Title, "Other".to_owned());
    assert_eq!(form.config().title, "Other");
    form.type_into(Field::Title, String::new());
    assert_eq!(form.config().title, "");
}

#[test]
fn the_title_of_the_journey_reaches_the_tags() {
    let mut form = Form::default();
    form.type_into(Field::Title, "My Test Page".to_owned());
    assert!(meta_tags(form.config()).contains(r#"og:title" content="My Test Page""#));
}
