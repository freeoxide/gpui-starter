use std::collections::{BTreeMap, BTreeSet};

use crate::error::{GenError, GenResult};
use crate::paths::validate_pattern;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tier {
    Core,
    Standard,
    Addable,
    Experimental,
}

impl Tier {
    pub fn as_str(&self) -> &'static str {
        match self {
            Tier::Core => "core",
            Tier::Standard => "standard",
            Tier::Addable => "addable",
            Tier::Experimental => "experimental",
        }
    }
    pub fn parse(value: &str, module_id: &str) -> GenResult<Self> {
        match value.to_ascii_lowercase().replace('_', "-").as_str() {
            "core" => Ok(Tier::Core),
            "standard" => Ok(Tier::Standard),
            "addable" | "supported" | "supported-add" | "feature" => Ok(Tier::Addable),
            "experimental" | "showcase" | "showcase-only" => Ok(Tier::Experimental),
            other => Err(GenError::usage(format!(
                "module {module_id}: unknown tier {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone)]
pub struct PageDef {
    pub variant: String,
    pub host: String,
    pub title_key: String,
    pub title: String,
    pub icon: String,
    pub ctor: String,
}

#[derive(Debug, Clone)]
pub struct CommandDef {
    pub id: String,
    pub title: String,
    pub page: Option<String>,
}

#[derive(Debug, Clone)]
pub struct DepDef {
    pub name: String,
    pub spec: Option<toml::Value>,
    pub target: Option<String>,
}

#[derive(Debug, Clone)]
pub struct MigrationDef {
    pub version: String,
    pub name: String,
    pub file: Option<String>,
    pub sql: String,
}

#[derive(Debug, Clone)]
pub struct ServerDef {
    pub crate_name: String,
    pub protocol: Option<String>,
    pub recipe: Option<String>,
    pub port: Option<u16>,
    pub host: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ModuleDef {
    pub id: String,
    pub label: String,
    pub feature: Option<String>,
    pub tier: Tier,
    pub group: String,
    pub order: i64,
    pub experimental: bool,
    pub files: Vec<String>,
    pub deps: Vec<DepDef>,
    pub dep_features: Vec<String>,
    pub optional_features: Vec<String>,
    pub locale_files: Vec<String>,
    pub exclude: Vec<String>,
    pub requires: Vec<String>,
    pub conflicts: Vec<String>,
    pub platforms: Vec<String>,
    pub pages: Vec<PageDef>,
    pub commands: Vec<CommandDef>,
    pub locales: Vec<String>,
    pub assets: Vec<String>,
    pub migrations: Vec<MigrationDef>,
    pub server: Option<ServerDef>,
    pub tests: Vec<String>,
    pub init: Option<String>,
}

const DEFAULT_GROUP: &str = "Other";

impl ModuleDef {
    pub fn is_experimental(&self) -> bool {
        self.experimental || self.tier == Tier::Experimental
    }
}

#[derive(Debug, Clone)]
pub struct ModuleGroup<'a> {
    pub title: &'a str,
    pub modules: Vec<&'a ModuleDef>,
}

#[derive(Debug, Clone)]
pub struct Manifest {
    pub modules: BTreeMap<String, ModuleDef>,
}

type Table = toml::value::Table;

fn module_ctx(id: &str, field: &str) -> String {
    format!("module {id}: {field}")
}

fn get_table<'a>(table: &'a Table, keys: &[&str]) -> Option<&'a toml::Value> {
    for key in keys {
        if let Some(value) = table.get(*key) {
            return Some(value);
        }
    }
    None
}

fn as_table<'a>(value: &'a toml::Value, ctx: &str) -> GenResult<&'a Table> {
    value
        .as_table()
        .ok_or_else(|| GenError::usage(format!("{ctx}: expected table")))
}

fn get_string(table: &Table, keys: &[&str], ctx: &str) -> GenResult<Option<String>> {
    match get_table(table, keys) {
        None => Ok(None),
        Some(toml::Value::String(s)) => Ok(Some(s.clone())),
        Some(_) => Err(GenError::usage(format!("{ctx}: expected string"))),
    }
}

fn get_bool(table: &Table, keys: &[&str], ctx: &str) -> GenResult<bool> {
    match get_table(table, keys) {
        None => Ok(false),
        Some(toml::Value::Boolean(b)) => Ok(*b),
        Some(_) => Err(GenError::usage(format!("{ctx}: expected boolean"))),
    }
}

fn get_i64(table: &Table, keys: &[&str], ctx: &str) -> GenResult<i64> {
    match get_table(table, keys) {
        None => Ok(0),
        Some(toml::Value::Integer(i)) => Ok(*i),
        Some(toml::Value::Float(f)) => Ok(*f as i64),
        Some(_) => Err(GenError::usage(format!("{ctx}: expected integer"))),
    }
}

fn get_string_vec(table: &Table, keys: &[&str], ctx: &str) -> GenResult<Vec<String>> {
    match get_table(table, keys) {
        None => Ok(Vec::new()),
        Some(toml::Value::String(s)) => Ok(vec![s.clone()]),
        Some(toml::Value::Array(items)) => {
            let mut out = Vec::new();
            for item in items {
                match item {
                    toml::Value::String(s) => out.push(s.clone()),
                    toml::Value::Integer(i) => out.push(i.to_string()),
                    _ => return Err(GenError::usage(format!("{ctx}: expected string array"))),
                }
            }
            Ok(out)
        }
        Some(_) => Err(GenError::usage(format!("{ctx}: expected array"))),
    }
}

fn get_array(table: &Table, keys: &[&str], ctx: &str) -> GenResult<Vec<toml::Value>> {
    match get_table(table, keys) {
        None => Ok(Vec::new()),
        Some(toml::Value::Array(items)) => Ok(items.clone()),
        Some(_) => Err(GenError::usage(format!("{ctx}: expected array"))),
    }
}

pub fn snake_case(value: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = value.chars().collect();
    for (index, ch) in chars.iter().enumerate() {
        if ch.is_ascii_uppercase() {
            let prev = if index > 0 {
                Some(chars[index - 1])
            } else {
                None
            };
            let next = chars.get(index + 1).copied();
            let boundary = match prev {
                Some(p) if p.is_ascii_lowercase() || p.is_ascii_digit() => true,
                Some(p)
                    if p.is_ascii_uppercase() && next.is_some_and(|n| n.is_ascii_lowercase()) =>
                {
                    true
                }
                _ => false,
            };
            if boundary && !out.is_empty() && !out.ends_with('_') {
                out.push('_');
            }
            out.push(ch.to_ascii_lowercase());
        } else if *ch == '-' || *ch == ' ' {
            if !out.is_empty() && !out.ends_with('_') {
                out.push('_');
            }
        } else {
            out.push(ch.to_ascii_lowercase());
        }
    }
    while out.ends_with('_') {
        out.pop();
    }
    out
}

fn title_from_variant(variant: &str) -> String {
    snake_case(variant)
        .split('_')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<String>>()
        .join(" ")
}

fn parse_page(value: &toml::Value, module_id: &str) -> GenResult<PageDef> {
    let ctx = module_ctx(module_id, "pages");
    let table = match value {
        toml::Value::String(s) => {
            let variant = s.clone();
            let module_path = snake_case(&variant);
            let kebab = module_path.replace('_', "-");
            let title_key = format!("nav_{module_path}");
            return Ok(PageDef {
                title: title_from_variant(&variant),
                ctor: format!("crate::features::pages::{module_path}::{variant}Page::new()"),
                variant,
                host: kebab,
                title_key,
                icon: "Inbox".to_string(),
            });
        }
        toml::Value::Table(t) => t,
        _ => return Err(GenError::usage(format!("{ctx}: expected table or string"))),
    };
    let variant = get_string(table, &["variant", "name", "id"], &ctx)?
        .ok_or_else(|| GenError::usage(format!("{ctx}: missing variant")))?;
    let module_path = get_string(table, &["module_path", "module", "mod", "path"], &ctx)?
        .unwrap_or_else(|| snake_case(&variant));
    let host = get_string(table, &["host"], &ctx)?.unwrap_or_else(|| module_path.replace('_', "-"));
    let title_key = get_string(table, &["title_key", "title-key", "key"], &ctx)?
        .unwrap_or_else(|| format!("nav_{module_path}"));
    let title = get_string(table, &["title", "label"], &ctx)?.unwrap_or_else(|| {
        title_key
            .strip_prefix("nav_")
            .map(title_from_variant)
            .unwrap_or_else(|| title_from_variant(&variant))
    });
    let icon = get_string(table, &["icon"], &ctx)?.unwrap_or_else(|| "Inbox".to_string());
    let ctor = get_string(table, &["ctor", "constructor", "create"], &ctx)?
        .unwrap_or_else(|| format!("crate::features::pages::{module_path}::{variant}Page::new()"));
    Ok(PageDef {
        variant,
        host,
        title_key,
        title,
        icon,
        ctor,
    })
}

fn parse_command(value: &toml::Value, module_id: &str) -> GenResult<CommandDef> {
    let ctx = module_ctx(module_id, "commands");
    match value {
        toml::Value::String(s) => Ok(CommandDef {
            id: s.clone(),
            title: title_from_variant(&snake_case(s).replace('.', "_")),
            page: None,
        }),
        toml::Value::Table(table) => {
            let id = get_string(table, &["id", "name", "command"], &ctx)?
                .ok_or_else(|| GenError::usage(format!("{ctx}: missing id")))?;
            let title = get_string(table, &["title", "label"], &ctx)?.unwrap_or_else(|| id.clone());
            let page = get_string(table, &["page", "variant"], &ctx)?;
            Ok(CommandDef { id, title, page })
        }
        _ => Err(GenError::usage(format!("{ctx}: expected table or string"))),
    }
}

fn parse_dep(value: &toml::Value, module_id: &str) -> GenResult<DepDef> {
    let ctx = module_ctx(module_id, "deps");
    match value {
        toml::Value::String(s) => Ok(DepDef {
            name: s.clone(),
            spec: None,
            target: None,
        }),
        toml::Value::Table(table) => {
            let name = get_string(table, &["name", "id", "crate"], &ctx)?
                .ok_or_else(|| GenError::usage(format!("{ctx}: missing name")))?;
            let target = get_string(table, &["target"], &ctx)?;
            let mut filtered = Table::new();
            for (key, val) in table.iter() {
                if !matches!(key.as_str(), "name" | "id" | "crate" | "target") {
                    filtered.insert(key.clone(), val.clone());
                }
            }
            let spec = if filtered.is_empty() {
                None
            } else {
                Some(toml::Value::Table(filtered))
            };
            Ok(DepDef { name, spec, target })
        }
        _ => Err(GenError::usage(format!("{ctx}: expected table or string"))),
    }
}

fn migration_stem(raw: &str) -> String {
    let base = raw.rsplit('/').next().unwrap_or(raw);
    base.strip_suffix(".sql").unwrap_or(base).to_string()
}

fn parse_migration(value: &toml::Value, module_id: &str) -> GenResult<MigrationDef> {
    let ctx = module_ctx(module_id, "migrations");
    match value {
        toml::Value::String(s) => {
            if let Some((version, name)) = s.split_once(':') {
                return Ok(MigrationDef {
                    version: version.trim().to_string(),
                    name: name.trim().to_string(),
                    file: None,
                    sql: String::new(),
                });
            }
            let stem = migration_stem(s);
            let file = if s.ends_with(".sql") {
                Some(s.clone())
            } else {
                None
            };
            Ok(MigrationDef {
                version: stem.clone(),
                name: stem,
                file,
                sql: String::new(),
            })
        }
        toml::Value::Integer(i) => Ok(MigrationDef {
            version: i.to_string(),
            name: format!("migration-{i}"),
            file: None,
            sql: String::new(),
        }),
        toml::Value::Table(table) => {
            let file = get_string(table, &["file", "path", "sql_file"], &ctx)?;
            let sql = get_string(table, &["sql"], &ctx)?.unwrap_or_default();
            let version = match get_table(table, &["version", "id"]) {
                Some(toml::Value::String(s)) => s.clone(),
                Some(toml::Value::Integer(i)) => i.to_string(),
                None => match &file {
                    Some(f) => migration_stem(f),
                    None => return Err(GenError::usage(format!("{ctx}: missing version"))),
                },
                Some(_) => {
                    return Err(GenError::usage(format!(
                        "{ctx}: version expected string or integer"
                    )));
                }
            };
            let name = get_string(table, &["name"], &ctx)?.unwrap_or_else(|| match &file {
                Some(f) => migration_stem(f),
                None => version.clone(),
            });
            Ok(MigrationDef {
                version,
                name,
                file,
                sql,
            })
        }
        _ => Err(GenError::usage(format!(
            "{ctx}: expected table, string, or integer"
        ))),
    }
}

fn parse_server(table: &Table, module_id: &str) -> GenResult<Option<ServerDef>> {
    let ctx = module_ctx(module_id, "server");
    let crate_name = get_string(table, &["crate", "crate_name", "name"], &ctx)?;
    let protocol = get_string(table, &["protocol", "protocol_crate"], &ctx)?;
    let recipe = get_string(table, &["recipe", "command"], &ctx)?;
    let host = get_string(table, &["host", "bind"], &ctx)?;
    let port = match get_table(table, &["port"]) {
        None => None,
        Some(toml::Value::Integer(i)) => Some(
            u16::try_from(*i).map_err(|_| GenError::usage(format!("{ctx}: invalid port {i}")))?,
        ),
        Some(toml::Value::String(s)) => Some(
            s.parse::<u16>()
                .map_err(|_| GenError::usage(format!("{ctx}: invalid port")))?,
        ),
        Some(_) => return Err(GenError::usage(format!("{ctx}: port expected integer"))),
    };
    if crate_name.is_none() && protocol.is_none() && recipe.is_none() {
        return Ok(None);
    }
    let crate_name = crate_name.unwrap_or_else(|| module_id.to_string());
    Ok(Some(ServerDef {
        crate_name,
        protocol,
        recipe,
        port,
        host,
    }))
}

fn parse_module(id: &str, table: &Table) -> GenResult<ModuleDef> {
    let ctx = module_ctx(id, "module");
    const TABLE_ARRAY_KEYS: &[&str] = &[
        "deps",
        "dependencies",
        "pages",
        "page",
        "commands",
        "command",
        "migrations",
        "migration",
    ];
    for (key, value) in table.iter() {
        let array_of_tables =
            matches!(value, toml::Value::Array(items) if items.iter().any(|item| item.is_table()));
        if (value.is_table() && key != "server")
            || (array_of_tables && !TABLE_ARRAY_KEYS.contains(&key.as_str()))
        {
            return Err(GenError::usage(
                "modules.toml: use either [module.*] tables or [[modules]] arrays, not both",
            ));
        }
    }
    let label =
        get_string(table, &["label", "title", "name"], &ctx)?.unwrap_or_else(|| id.to_string());
    let feature_raw = get_string(table, &["feature", "cargo_feature"], &ctx)?;
    let feature = match feature_raw {
        None => Some(id.to_string()),
        Some(s) if s.is_empty() => None,
        Some(s) => Some(s),
    };
    let tier_raw =
        get_string(table, &["tier", "kind"], &ctx)?.unwrap_or_else(|| "addable".to_string());
    let mut tier = Tier::parse(&tier_raw, id)?;
    let experimental = get_bool(table, &["experimental"], &ctx)?;
    if experimental && tier == Tier::Addable {
        tier = Tier::Experimental;
    }
    let group = get_string(table, &["group"], &ctx)?.unwrap_or_else(|| DEFAULT_GROUP.to_string());
    let order = get_i64(table, &["order"], &ctx)?;
    let mut files = get_string_vec(table, &["files", "paths", "sources"], &ctx)?;
    for pattern in files.iter_mut() {
        *pattern = validate_pattern(pattern)?;
    }
    let mut tests = get_string_vec(table, &["tests"], &ctx)?;
    for pattern in tests.iter_mut() {
        *pattern = validate_pattern(pattern)?;
    }
    let mut assets = get_string_vec(table, &["assets"], &ctx)?;
    for pattern in assets.iter_mut() {
        *pattern = validate_pattern(pattern)?;
    }
    let deps_raw = get_array(table, &["deps", "dependencies"], &ctx)?;
    let mut deps = Vec::new();
    for value in &deps_raw {
        deps.push(parse_dep(value, id)?);
    }
    let dep_features = get_string_vec(table, &["dep_features", "dependency_features"], &ctx)?;
    let optional_features = get_string_vec(table, &["optional_features"], &ctx)?;
    let locale_files = get_string_vec(table, &["locale_files", "locales_files"], &ctx)?;
    let mut exclude = get_string_vec(table, &["exclude", "excludes"], &ctx)?;
    for pattern in exclude.iter_mut() {
        *pattern = validate_pattern(pattern)?;
    }
    let requires = get_string_vec(table, &["requires", "depends_on", "requires_modules"], &ctx)?;
    let conflicts = get_string_vec(table, &["conflicts", "conflicts_with"], &ctx)?;
    let mut platforms = get_string_vec(table, &["platforms", "platform"], &ctx)?;
    if platforms.is_empty() {
        platforms.push("any".to_string());
    }
    let pages_raw = get_array(table, &["pages", "page"], &ctx)?;
    let mut pages = Vec::new();
    for value in &pages_raw {
        pages.push(parse_page(value, id)?);
    }
    let commands_raw = get_array(table, &["commands", "command"], &ctx)?;
    let mut commands = Vec::new();
    for value in &commands_raw {
        commands.push(parse_command(value, id)?);
    }
    let locales = get_string_vec(table, &["locales", "locale_keys", "i18n"], &ctx)?;
    let migrations_raw = get_array(table, &["migrations", "migration"], &ctx)?;
    let mut migrations = Vec::new();
    for value in &migrations_raw {
        migrations.push(parse_migration(value, id)?);
    }
    let server = match get_table(table, &["server"]) {
        None => None,
        Some(toml::Value::Table(t)) => parse_server(t, id)?,
        Some(toml::Value::String(s)) => Some(ServerDef {
            crate_name: s.clone(),
            protocol: None,
            recipe: None,
            port: None,
            host: None,
        }),
        Some(_) => return Err(GenError::usage(format!("{ctx}: server expected table"))),
    };
    let init = get_string(table, &["init", "init_hook"], &ctx)?;
    Ok(ModuleDef {
        id: id.to_string(),
        label,
        feature,
        tier,
        group,
        order,
        experimental,
        files,
        deps,
        dep_features,
        optional_features,
        locale_files,
        exclude,
        requires,
        conflicts,
        platforms,
        pages,
        commands,
        locales,
        assets,
        migrations,
        server,
        tests,
        init,
    })
}

pub fn parse_manifest(bytes: &[u8]) -> GenResult<Manifest> {
    let text = std::str::from_utf8(bytes)
        .map_err(|e| GenError::usage(format!("parse modules.toml: {e}")))?;
    let document: toml::Value =
        toml::from_str(text).map_err(|e| GenError::usage(format!("parse modules.toml: {e}")))?;
    let root = document
        .as_table()
        .ok_or_else(|| GenError::usage("modules.toml: expected table"))?
        .clone();
    if root.contains_key("module") && root.contains_key("modules") {
        return Err(GenError::usage(
            "modules.toml: use either [module.*] or [[modules]], not both",
        ));
    }
    let mut modules: BTreeMap<String, ModuleDef> = BTreeMap::new();
    let mut found = false;
    if let Some(toml::Value::Table(inner)) = root.get("module").or_else(|| root.get("modules")) {
        for (id, value) in inner.iter() {
            match value {
                toml::Value::Table(table) => {
                    if modules
                        .insert(id.clone(), parse_module(id, table)?)
                        .is_some()
                    {
                        return Err(GenError::usage(format!("duplicate module {id}")));
                    }
                    found = true;
                }
                toml::Value::Array(_) => {
                    return Err(GenError::usage(
                        "modules.toml: use either [module.*] tables or [[modules]] arrays, not both",
                    ));
                }
                _ => {
                    return Err(GenError::usage(format!(
                        "modules.toml: module.{id} must be a table"
                    )));
                }
            }
        }
    }
    if !found
        && let Some(toml::Value::Array(items)) = root.get("modules").or_else(|| root.get("module"))
    {
        for item in items.iter() {
            let table = as_table(item, "modules")?;
            let mid = get_string(table, &["id", "name"], "modules")?
                .ok_or_else(|| GenError::usage("modules entry: missing id"))?;
            if modules
                .insert(mid.clone(), parse_module(&mid, table)?)
                .is_some()
            {
                return Err(GenError::usage(format!("duplicate module {mid}")));
            }
        }
    }
    if modules.is_empty() {
        return Err(GenError::usage("modules.toml: no modules found"));
    }
    let manifest = Manifest { modules };
    manifest.validate()?;
    Ok(manifest)
}

fn is_valid_rust_ident(value: &str) -> bool {
    const KEYWORDS: &[&str] = &[
        "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum",
        "extern", "false", "fn", "for", "gen", "if", "impl", "in", "let", "loop", "match", "mod",
        "move", "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super",
        "trait", "true", "try", "type", "unsafe", "use", "where", "while", "abstract", "become",
        "box", "do", "final", "macro", "override", "priv", "typeof", "unsized", "virtual", "yield",
    ];
    let mut chars = value.chars();
    match chars.next() {
        Some(first) if first.is_alphabetic() || first == '_' => {}
        _ => return false,
    }
    if value == "_" || KEYWORDS.contains(&value) {
        return false;
    }
    chars.all(|c| c.is_alphanumeric() || c == '_')
}

impl Manifest {
    pub fn sorted_modules(&self) -> Vec<&ModuleDef> {
        let mut out: Vec<&ModuleDef> = self.modules.values().collect();
        out.sort_by(|a, b| a.order.cmp(&b.order).then_with(|| a.id.cmp(&b.id)));
        out
    }

    pub fn groups(&self) -> Vec<ModuleGroup<'_>> {
        let mut groups: Vec<ModuleGroup> = Vec::new();
        let mut placed = BTreeSet::new();
        for module in self.sorted_modules() {
            if module.tier == Tier::Core {
                continue;
            }
            let index = groups
                .iter()
                .position(|group| group.title == module.group)
                .unwrap_or_else(|| {
                    groups.push(ModuleGroup {
                        title: &module.group,
                        modules: Vec::new(),
                    });
                    groups.len() - 1
                });
            self.place_after_required(module, &mut groups[index], &mut placed);
        }
        groups
    }

    fn place_after_required<'a>(
        &'a self,
        module: &'a ModuleDef,
        group: &mut ModuleGroup<'a>,
        placed: &mut BTreeSet<&'a str>,
    ) {
        if !placed.insert(&module.id) {
            return;
        }
        for required in module.requires.iter().filter_map(|id| self.modules.get(id)) {
            if required.group == module.group && required.tier != Tier::Core {
                self.place_after_required(required, group, placed);
            }
        }
        group.modules.push(module);
    }

    pub fn labels<'a>(&self, ids: impl IntoIterator<Item = &'a String>) -> String {
        ids.into_iter()
            .map(|id| {
                self.modules
                    .get(id)
                    .map_or(id.as_str(), |module| module.label.as_str())
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    pub fn dependents(&self, resolved: &BTreeSet<String>, id: &str) -> Vec<String> {
        resolved
            .iter()
            .filter(|other| {
                self.modules
                    .get(other.as_str())
                    .is_some_and(|module| module.requires.iter().any(|required| required == id))
            })
            .cloned()
            .collect()
    }

    pub fn canonical_id(&self, id_or_feature: &str) -> Option<String> {
        if self.modules.contains_key(id_or_feature) {
            return Some(id_or_feature.to_string());
        }
        for module in self.modules.values() {
            if module.feature.as_deref() == Some(id_or_feature) {
                return Some(module.id.clone());
            }
        }
        None
    }

    pub fn validate(&self) -> GenResult<()> {
        let mut variants: BTreeMap<String, String> = BTreeMap::new();
        let mut hosts: BTreeMap<String, String> = BTreeMap::new();
        let mut title_keys: BTreeMap<String, String> = BTreeMap::new();
        let mut commands: BTreeMap<String, String> = BTreeMap::new();
        let mut features: BTreeMap<String, String> = BTreeMap::new();
        let mut migration_versions: BTreeMap<String, String> = BTreeMap::new();
        for module in self.modules.values() {
            if module.id.is_empty() {
                return Err(GenError::usage("module id must be non-empty"));
            }
            if let Some(feature) = &module.feature
                && feature != &module.id
                && self.modules.contains_key(feature)
            {
                return Err(GenError::usage(format!(
                    "module {}: feature {feature} collides with module id {feature}",
                    module.id
                )));
            }
            if let Some(feature) = &module.feature
                && (feature == "default"
                    || feature.is_empty()
                    || !feature
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'))
            {
                return Err(GenError::usage(format!(
                    "module {}: invalid cargo feature {feature}",
                    module.id
                )));
            }
            if let Some(feature) = &module.feature
                && let Some(other) = features.insert(feature.clone(), module.id.clone())
            {
                return Err(GenError::usage(format!(
                    "duplicate cargo feature {feature} in {other} and {}",
                    module.id
                )));
            }
            for page in &module.pages {
                if !is_valid_rust_ident(&page.variant) {
                    return Err(GenError::usage(format!(
                        "module {}: page variant {} is not a valid Rust identifier",
                        module.id, page.variant
                    )));
                }
                if !is_valid_rust_ident(&page.icon) {
                    return Err(GenError::usage(format!(
                        "module {}: page icon {} is not a valid Rust identifier",
                        module.id, page.icon
                    )));
                }
                if let Some(other) = variants.insert(page.variant.clone(), module.id.clone()) {
                    return Err(GenError::usage(format!(
                        "duplicate page variant {} in {other} and {}",
                        page.variant, module.id
                    )));
                }
                if let Some(other) = hosts.insert(page.host.clone(), module.id.clone()) {
                    return Err(GenError::usage(format!(
                        "duplicate page host {} in {other} and {}",
                        page.host, module.id
                    )));
                }
                if page.host.is_empty() || page.variant.is_empty() {
                    return Err(GenError::usage(format!(
                        "module {}: page variant and host must be non-empty",
                        module.id
                    )));
                }
                if let Some(other) = title_keys.insert(page.title_key.clone(), module.id.clone())
                    && (other != module.id
                        || module
                            .pages
                            .iter()
                            .filter(|p| p.title_key == page.title_key)
                            .count()
                            > 1)
                {
                    return Err(GenError::usage(format!(
                        "duplicate title key {} in {other} and {}",
                        page.title_key, module.id
                    )));
                }
            }
            for command in &module.commands {
                if command.id.is_empty() {
                    return Err(GenError::usage(format!(
                        "module {}: empty command id",
                        module.id
                    )));
                }
                if let Some(other) = commands.insert(command.id.clone(), module.id.clone()) {
                    return Err(GenError::usage(format!(
                        "duplicate command {} in {other} and {}",
                        command.id, module.id
                    )));
                }
            }
            for migration in &module.migrations {
                if let Some(other) =
                    migration_versions.insert(migration.version.clone(), module.id.clone())
                {
                    return Err(GenError::usage(format!(
                        "duplicate migration version {} in {other} and {}",
                        migration.version, module.id
                    )));
                }
            }
            for required in &module.requires {
                if self.canonical_id(required).as_deref() == Some(module.id.as_str()) {
                    return Err(GenError::usage(format!(
                        "module {} requires itself",
                        module.id
                    )));
                }
                if !self.modules.contains_key(required) && self.canonical_id(required).is_none() {
                    return Err(GenError::usage(format!(
                        "module {} requires unknown module {required}",
                        module.id
                    )));
                }
            }
            for conflict in &module.conflicts {
                if self.canonical_id(conflict).as_deref() == Some(module.id.as_str()) {
                    return Err(GenError::usage(format!(
                        "module {} conflicts with itself",
                        module.id
                    )));
                }
                if !self.modules.contains_key(conflict) && self.canonical_id(conflict).is_none() {
                    return Err(GenError::usage(format!(
                        "module {} conflicts with unknown module {conflict}",
                        module.id
                    )));
                }
            }
        }
        Ok(())
    }

    pub fn core_ids(&self) -> BTreeSet<String> {
        self.modules
            .values()
            .filter(|m| m.tier == Tier::Core)
            .map(|m| m.id.clone())
            .collect()
    }

    pub fn standard_ids(&self) -> BTreeSet<String> {
        self.modules
            .values()
            .filter(|m| matches!(m.tier, Tier::Core | Tier::Standard))
            .map(|m| m.id.clone())
            .collect()
    }

    pub fn all_ids(&self) -> BTreeSet<String> {
        self.modules.keys().cloned().collect()
    }
}

pub fn migration_sort_key(version: &str) -> (i64, String) {
    match version.parse::<i64>() {
        Ok(n) => (n, version.to_string()),
        Err(_) => (i64::MAX, version.to_string()),
    }
}
