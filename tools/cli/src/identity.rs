const SOURCE_PROJECT_DIRS: &str = r#""com", "gpui-starter", "GPUI Starter""#;
const SOURCE_APP_ID: &str = "com.gpui-starter.app";
const SOURCE_NAME: &str = "GPUI Starter";
const SOURCE_CRATE: &str = "gpui-starter";
const SOURCE_LIB: &str = "gpui_starter";
const SOURCE_ENV: &str = "GPUI_STARTER";

pub struct Identity {
    replacements: [(&'static str, String); 6],
}

impl Identity {
    pub fn new(name: &str, crate_name: &str, app_id: &str) -> Self {
        let lib_name = crate_name.replace('-', "_");
        let env_prefix = lib_name.to_ascii_uppercase();
        Self {
            replacements: [
                (SOURCE_PROJECT_DIRS, project_dirs_args(name, app_id)),
                (SOURCE_APP_ID, app_id.to_string()),
                (SOURCE_NAME, name.to_string()),
                (SOURCE_CRATE, crate_name.to_string()),
                (SOURCE_LIB, lib_name),
                (SOURCE_ENV, env_prefix),
            ],
        }
    }

    pub fn rewrite(&self, text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        let mut copied = 0;
        let mut next = self
            .replacements
            .each_ref()
            .map(|(from, _)| text.find(from));
        while let Some((at, from, to)) = self
            .replacements
            .iter()
            .zip(next)
            .filter_map(|((from, to), at)| at.map(|at| (at, *from, to)))
            .min_by_key(|(at, from, _)| (*at, std::cmp::Reverse(from.len())))
        {
            out.push_str(&text[copied..at]);
            out.push_str(to);
            copied = at + from.len();
            for ((from, _), found) in self.replacements.iter().zip(&mut next) {
                if found.is_some_and(|found| found < copied) {
                    *found = text[copied..].find(from).map(|at| copied + at);
                }
            }
        }
        out.push_str(&text[copied..]);
        out
    }
}

fn project_dirs_args(name: &str, app_id: &str) -> String {
    let (qualifier, organization) = app_id.split_once('.').unwrap_or(("", app_id));
    let organization = organization
        .rsplit_once('.')
        .map_or(organization, |(organization, _)| organization);
    [qualifier, organization, name]
        .map(crate::render::rust_str)
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewrites_every_form_of_the_source_name() {
        let identity = Identity::new("Field Notes", "field-notes", "org.acme.notes");
        for (from, to) in [
            (
                r#"ProjectDirs::from("com", "gpui-starter", "GPUI Starter")"#,
                r#"ProjectDirs::from("org", "acme", "Field Notes")"#,
            ),
            ("com.gpui-starter.app.instance", "org.acme.notes.instance"),
            ("gpui-starter://auth", "field-notes://auth"),
            ("gpui_starter::startup", "field_notes::startup"),
            ("GPUI_STARTER_HOME", "FIELD_NOTES_HOME"),
            ("Welcome to GPUI Starter", "Welcome to Field Notes"),
        ] {
            assert_eq!(identity.rewrite(from), to);
        }
    }

    fn reference_rewrite(identity: &Identity, text: &str) -> String {
        let mut out = String::new();
        let mut rest = text;
        while let Some((at, from, to)) = identity
            .replacements
            .iter()
            .filter_map(|(from, to)| rest.find(from).map(|at| (at, *from, to)))
            .min_by_key(|(at, from, _)| (*at, std::cmp::Reverse(from.len())))
        {
            out.push_str(&rest[..at]);
            out.push_str(to);
            rest = &rest[at + from.len()..];
        }
        out.push_str(rest);
        out
    }

    #[test]
    fn rewrite_agrees_with_the_reference_on_overlapping_needles() {
        let identity = Identity::new("GPUI_STARTER é", "gpui-starter-界", "com.gpui-starter.mine");
        let parts = [
            SOURCE_PROJECT_DIRS,
            SOURCE_APP_ID,
            SOURCE_NAME,
            SOURCE_CRATE,
            SOURCE_LIB,
            SOURCE_ENV,
            "\"com\", ",
            "com.",
            "gpui",
            "-starter",
            "GPUI ",
            "é界 ",
        ];
        for a in parts {
            for b in parts {
                for c in parts {
                    for text in [format!("{a}{b}{c}"), format!("é{a} {b}界{c}{a}")] {
                        assert_eq!(
                            identity.rewrite(&text),
                            reference_rewrite(&identity, &text),
                            "{text:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_new_name_that_contains_the_source_name_is_not_rewritten_twice() {
        let identity = Identity::new(
            "My GPUI Starter",
            "my-gpui-starter",
            "com.gpui-starter.mine",
        );
        assert_eq!(
            identity.rewrite("GPUI Starter gpui-starter com.gpui-starter.app"),
            "My GPUI Starter my-gpui-starter com.gpui-starter.mine"
        );
    }
}
