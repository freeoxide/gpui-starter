use std::collections::HashSet;
use std::rc::Rc;

use gpui_kit::SharedString;

fn embedded_theme_names() -> Vec<(SharedString, Vec<SharedString>)> {
    crate::platform::assets::embedded_themes()
        .into_iter()
        .map(|(file, json)| {
            let names = serde_json::from_str::<gpui_kit::component::theme::ThemeSet>(&json)
                .unwrap_or_else(|err| panic!("{file}: {err}"))
                .themes
                .iter()
                .map(|theme| theme.name.clone())
                .collect::<Vec<_>>();
            (file, names)
        })
        .collect()
}

#[test]
fn embedded_theme_file_count_is_24() {
    assert_eq!(crate::platform::assets::embedded_themes().len(), 24);
}

#[test]
fn apply_config_resolves_chart_grid_for_every_embedded_theme() {
    for (file, json) in crate::platform::assets::embedded_themes() {
        let set = serde_json::from_str::<gpui_kit::component::theme::ThemeSet>(&json)
            .unwrap_or_else(|err| panic!("{file}: {err}"));
        for config in set.themes {
            let name = config.name.clone();
            let explicit = config.colors.chart_grid.clone();
            let mut theme = gpui_kit::component::Theme::default();
            theme.apply_config(&Rc::new(config));

            let expected = match explicit.as_deref() {
                Some(value) => gpui_kit::component::theme::try_parse_color(value)
                    .unwrap_or_else(|err| panic!("{file} {name}: {value}: {err}")),
                None => theme.border.opacity(0.6),
            };
            assert_eq!(theme.chart_grid, expected, "{file}: {name}");
        }
    }
}

const SEMANTIC_FALLBACK_FEEDS: &[&str] = &[
    "background",
    "border",
    "foreground",
    "primary.background",
    "secondary.background",
    "base.red",
    "base.green",
    "base.yellow",
    "base.blue",
    "base.cyan",
];

#[test]
fn every_embedded_theme_sets_the_palette_semantic_families_derive_from() {
    for (file, json) in crate::platform::assets::embedded_themes() {
        let set = serde_json::from_str::<serde_json::Value>(&json)
            .unwrap_or_else(|err| panic!("{file}: {err}"));
        let themes = set
            .get("themes")
            .and_then(|themes| themes.as_array())
            .unwrap_or_else(|| panic!("{file}: no themes array"));
        for theme in themes {
            let name = theme
                .get("name")
                .and_then(|name| name.as_str())
                .unwrap_or("");
            let colors = theme
                .get("colors")
                .and_then(|colors| colors.as_object())
                .unwrap_or_else(|| panic!("{file} {name}: no colors object"));
            for key in SEMANTIC_FALLBACK_FEEDS {
                assert!(
                    colors.contains_key(*key),
                    "{file} {name}: {key} unset, chart/danger/success/warning/info/sidebar fall back to the kit Default palette"
                );
            }
        }
    }
}

#[test]
fn every_embedded_theme_registers_and_resolves_by_name() {
    let mut registry = gpui_kit::component::ThemeRegistry::default();
    for (file, json) in crate::platform::assets::embedded_themes() {
        registry
            .load_themes_from_str(&json)
            .unwrap_or_else(|err| panic!("{file}: {err}"));
    }

    let mut expected = 0;
    for (file, names) in embedded_theme_names() {
        assert!(!names.is_empty(), "{file} carries no themes");
        expected += names.len();
        for name in names {
            assert!(
                registry.themes().contains_key(&name),
                "{file}: {name} missing from registry"
            );
        }
    }
    assert_eq!(
        registry.themes().len(),
        expected,
        "a duplicate theme name made load_themes_from_str silently skip it"
    );
}

#[test]
fn embedded_themes_do_not_collide_with_registry_defaults() {
    for (file, names) in embedded_theme_names() {
        for name in names {
            assert!(
                !matches!(name.as_str(), "Default Light" | "Default Dark"),
                "{file}: {name} collides with a registry default and would be skipped"
            );
        }
    }
}

#[test]
fn restore_reloads_every_embedded_file_into_a_cleared_registry() {
    let mut registry = gpui_kit::component::ThemeRegistry::default();
    let dropped = super::dropped_embedded_themes(&registry);
    assert_eq!(
        dropped.len(),
        crate::platform::assets::embedded_themes().len()
    );
    super::restore_embedded_themes(&mut registry, &dropped);
    for (file, names) in embedded_theme_names() {
        for name in names {
            assert!(
                registry.themes().contains_key(&name),
                "{file}: {name} missing after restore"
            );
        }
    }
    assert!(
        super::dropped_embedded_themes(&registry).is_empty(),
        "a full registry must not be touched again"
    );
}

#[test]
fn restore_reloads_only_files_with_missing_themes() {
    let mut registry = gpui_kit::component::ThemeRegistry::default();
    let files = crate::platform::assets::embedded_themes();
    let (head, tail) = files.split_at(files.len() / 2);
    for (file, json) in head {
        registry
            .load_themes_from_str(json)
            .unwrap_or_else(|err| panic!("{file}: {err}"));
    }

    let dropped = super::dropped_embedded_themes(&registry);
    assert_eq!(dropped.len(), tail.len());
    super::restore_embedded_themes(&mut registry, &dropped);
    for (file, names) in embedded_theme_names() {
        for name in names {
            assert!(
                registry.themes().contains_key(&name),
                "{file}: {name} missing after partial restore"
            );
        }
    }
}

#[test]
fn every_embedded_theme_color_is_a_known_key_and_parses() {
    let default_config = gpui_kit::component::theme::ThemeConfigColors::default();
    let known: HashSet<String> = serde_json::to_value(default_config)
        .unwrap()
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect();
    assert!(!known.is_empty(), "an empty key set would pass every file");

    for (file, json) in crate::platform::assets::embedded_themes() {
        let set = serde_json::from_str::<serde_json::Value>(&json)
            .unwrap_or_else(|err| panic!("{file}: {err}"));
        let themes = set
            .get("themes")
            .and_then(|themes| themes.as_array())
            .unwrap_or_else(|| panic!("{file}: no themes array"));
        for theme in themes {
            let name = theme
                .get("name")
                .and_then(|name| name.as_str())
                .unwrap_or("");
            let colors = theme
                .get("colors")
                .and_then(|colors| colors.as_object())
                .unwrap_or_else(|| panic!("{file} {name}: no colors object"));
            for (key, value) in colors {
                assert!(
                    known.contains(key),
                    "{file} {name}: colors key {key} matches no ThemeConfigColors field"
                );
                let color = value
                    .as_str()
                    .unwrap_or_else(|| panic!("{file} {name}: {key} is not a string"));
                assert!(
                    gpui_kit::component::theme::try_parse_color(color).is_ok(),
                    "{file} {name}: {key} {color} is not a color"
                );
            }
        }
    }
}

#[test]
fn the_cached_names_are_every_embedded_theme_name() {
    let expected: Vec<SharedString> = embedded_theme_names()
        .into_iter()
        .flat_map(|(_, names)| names)
        .collect();
    assert_eq!(*super::EMBEDDED_THEME_NAMES, expected);
}

#[gpui_kit::test]
fn ensure_leaves_a_full_registry_unnotified(cx: &mut gpui_kit::TestAppContext) {
    cx.update(gpui_kit::component::theme::init);
    cx.update(super::register_embedded_themes);
    cx.run_until_parked();
    let notifications = Rc::new(std::cell::Cell::new(0usize));
    let counter = notifications.clone();
    cx.update(|cx| {
        cx.observe_global::<gpui_kit::component::ThemeRegistry>(move |_| {
            counter.set(counter.get() + 1);
        })
        .detach();
    });

    cx.update(super::ensure_embedded_themes);
    cx.run_until_parked();

    assert_eq!(notifications.get(), 0);
}
