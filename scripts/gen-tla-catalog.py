#!/usr/bin/env python3
import sys
import tomllib
import unicodedata
from pathlib import Path


def tla_str(value):
    return '"' + str(value).replace(chr(92), chr(92) * 2).replace('"', chr(92) + '"') + '"'


def tla_set(values):
    items = sorted({str(value) for value in values})
    if not items:
        return '{}'
    return '{' + ', '.join(tla_str(item) for item in items) + '}'


def tla_fn_set(name, mapping, domain, domain_var):
    lines = [name + ' == [' + domain_var + ' \\in ' + domain + ' |-> IF ' + domain_var + ' = ' + tla_str(sorted(mapping)[0]) + ' THEN ' + tla_set(mapping[sorted(mapping)[0]])]
    for key in sorted(mapping)[1:]:
        lines.append('ELSE IF ' + domain_var + ' = ' + tla_str(key) + ' THEN ' + tla_set(mapping[key]))
    lines.append('ELSE {}]')
    return '\n'.join(lines)


def tla_fn_value(name, mapping, domain, domain_var, fallback):
    keys = sorted(mapping)
    lines = [name + ' == [' + domain_var + ' \\in ' + domain + ' |-> IF ' + domain_var + ' = ' + tla_str(keys[0]) + ' THEN ' + tla_str(mapping[keys[0]])]
    for key in keys[1:]:
        lines.append('ELSE IF ' + domain_var + ' = ' + tla_str(key) + ' THEN ' + tla_str(mapping[key]))
    lines.append('ELSE ' + tla_str(fallback) + ']')
    return '\n'.join(lines)


def tla_fn_bool(name, true_set, domain):
    return name + ' == [m \\in ' + domain + ' |-> IF m \\in ' + tla_set(true_set) + ' THEN TRUE ELSE FALSE]'


RUST_WHITESPACE = '\t\n\v\f\r \x85\xa0\u1680\u2000\u2001\u2002\u2003\u2004\u2005\u2006\u2007\u2008\u2009\u200a\u2028\u2029\u202f\u205f\u3000'


def rust_trim(value):
    return value.strip(RUST_WHITESPACE)


def ascii_lower(value):
    return ''.join(chr(ord(ch) + 32) if 'A' <= ch <= 'Z' else ch for ch in value)


def snake_case(value):
    out = []
    chars = list(value)
    for index, ch in enumerate(chars):
        if 'A' <= ch <= 'Z':
            prev = chars[index - 1] if index > 0 else None
            nxt = chars[index + 1] if index + 1 < len(chars) else None
            boundary = bool(prev) and (('a' <= prev <= 'z') or ('0' <= prev <= '9') or ('A' <= prev <= 'Z' and nxt is not None and 'a' <= nxt <= 'z'))
            if boundary and out and out[-1] != '_':
                out.append('_')
            out.append(chr(ord(ch) + 32))
        elif ch == '-' or ch == ' ':
            if out and out[-1] != '_':
                out.append('_')
        else:
            out.append(chr(ord(ch) + 32) if 'A' <= ch <= 'Z' else ch)
    while out and out[-1] == '_':
        out.pop()
    return ''.join(out)


WINDOWS_RESERVED = {'con', 'prn', 'aux', 'nul', 'clock$', 'conin$', 'conout$', 'com1', 'com2', 'com3', 'com4', 'com5', 'com6', 'com7', 'com8', 'com9', 'lpt1', 'lpt2', 'lpt3', 'lpt4', 'lpt5', 'lpt6', 'lpt7', 'lpt8', 'lpt9'}


def normalize_asset_pattern(pattern):
    if pattern == '' or '\\' in pattern or pattern.startswith('/'):
        return None
    segments = []
    for segment in pattern.split('/'):
        if segment == '' or segment == '.':
            continue
        if segment == '..':
            return None
        if segment.endswith('.') or segment.endswith(' '):
            return None
        invalid = False
        for ch in segment:
            if unicodedata.category(ch) == 'Cc' or ch in '<>"|?:':
                invalid = True
        if invalid:
            return None
        if '*' not in segment and '?' not in segment:
            base = ascii_lower(segment.split('.')[0])
            if base in WINDOWS_RESERVED:
                return None
        segments.append(segment)
    if not segments:
        return None
    return '/'.join(segments)


def platform_matches(entry, current):
    value = ascii_lower(rust_trim(entry))
    if value in ('any', '*', 'all'):
        return True
    if value in ('native', 'desktop', 'native-only', 'not-wasm', 'not-web'):
        return current != 'wasm'
    if value in ('wasm', 'web', 'wasm-only', 'wasm-stub'):
        return current == 'wasm'
    return value == current


def platform_allows(platforms, current):
    if not platforms:
        return True
    positive = []
    for raw in platforms:
        entry = ascii_lower(rust_trim(str(raw)))
        if entry.startswith('!'):
            if platform_matches(entry[1:], current):
                return False
        else:
            positive.append(entry)
    if not positive:
        return True
    return any(platform_matches(entry, current) for entry in positive)


def canonical_tier(raw):
    value = str(raw).lower().replace('_', '-')
    if value == 'core':
        return 'core'
    if value == 'standard':
        return 'standard'
    if value in ('addable', 'supported', 'supported-add', 'feature'):
        return 'addable'
    if value in ('experimental', 'showcase', 'showcase-only'):
        return 'experimental'
    return value


def first_present(table, keys):
    for key in keys:
        if key in table:
            return True, table[key]
    return False, None


def closure_strict(module_id, requires, modules):
    seen = set()
    stack = list(requires.get(module_id, ()))
    while stack:
        current = stack.pop()
        if current in seen:
            continue
        seen.add(current)
        if current in modules:
            stack.extend(requires.get(current, ()))
    return seen


def main():
    root = Path(__file__).resolve().parent.parent
    check = '--check' in sys.argv[1:]
    data = tomllib.loads((root / 'modules.toml').read_text())
    raw_modules = data.get('module', {})
    modules = sorted(raw_modules)
    module_set = set(modules)
    feature_to_id = {}
    for mid in modules:
        found, raw_feature = first_present(raw_modules[mid], ('feature', 'cargo_feature'))
        if found and not isinstance(raw_feature, str):
            print(f'gen-tla-catalog: module {mid} has a non-string feature', file=sys.stderr)
            return 2
        effective_feature = mid if not found else (None if raw_feature == '' else raw_feature)
        if effective_feature is not None:
            if effective_feature in feature_to_id:
                print(f'gen-tla-catalog: duplicate effective feature {effective_feature!r} in {feature_to_id[effective_feature]} and {mid}', file=sys.stderr)
                return 2
            feature_to_id[effective_feature] = mid

    def modeled_vec(module, field):
        value = module.get(field, [])
        if isinstance(value, str):
            items = [value]
        elif isinstance(value, list):
            items = value
        else:
            return None
        for item in items:
            if isinstance(item, bool) or not isinstance(item, (str, int)):
                return None
            if isinstance(item, int) and not (-9223372036854775808 <= item <= 9223372036854775807):
                return None
        return [str(item) for item in items]
    tiers = {}
    requires = {}
    conflicts = {}
    platforms = {}
    hosts = {}
    variants = {}
    title_keys = {}
    commands = {}
    locales = {}
    assets = {}
    migrations = {}
    servers = {}
    allows_native = set()
    allows_wasm = set()
    for module_id in modules:
        module = raw_modules[module_id]
        alias_keys = {'kind', 'depends_on', 'conflicts_with', 'locale_keys', 'platform', 'requires_modules', 'i18n', 'page', 'command', 'migration'} & set(module)
        if alias_keys:
            print(f'gen-tla-catalog: module {module_id} uses alias keys {sorted(alias_keys)}; canonical keys only', file=sys.stderr)
            return 2
        page_list = module.get('pages', [])
        if isinstance(page_list, str) or not isinstance(page_list, list):
            print(f'gen-tla-catalog: module {module_id} pages must be a list', file=sys.stderr)
            return 2
        seen_hosts = set()
        seen_variants = set()
        seen_title_keys = set()
        for page in page_list:
            if not isinstance(page, dict):
                print(f'gen-tla-catalog: module {module_id} has a non-dict page', file=sys.stderr)
                return 2
            host_found, host = first_present(page, ('host',))
            variant_found, variant = first_present(page, ('variant', 'name', 'id'))
            if not host_found or not variant_found or not isinstance(host, str) or not isinstance(variant, str) or host == '' or variant == '':
                print(f'gen-tla-catalog: module {module_id} has a page without an explicit non-empty host and variant', file=sys.stderr)
                return 2
            if host in seen_hosts or variant in seen_variants:
                print(f'gen-tla-catalog: module {module_id} has a duplicate page host or variant', file=sys.stderr)
                return 2
            mp_found, mp_raw = first_present(page, ('module_path', 'module', 'mod', 'path'))
            if mp_found and not isinstance(mp_raw, str):
                print(f'gen-tla-catalog: module {module_id} page module_path must be a string', file=sys.stderr)
                return 2
            module_path = mp_raw if mp_found else snake_case(variant)
            tk_found, tk_raw = first_present(page, ('title_key', 'title-key', 'key'))
            if tk_found and not isinstance(tk_raw, str):
                print(f'gen-tla-catalog: module {module_id} page title_key must be a string', file=sys.stderr)
                return 2
            title_key = tk_raw if tk_found else f"nav_{module_path}"
            if title_key in seen_title_keys:
                print(f'gen-tla-catalog: module {module_id} has a duplicate page title key', file=sys.stderr)
                return 2
            seen_hosts.add(host)
            seen_variants.add(variant)
            seen_title_keys.add(title_key)
        hosts[module_id] = seen_hosts
        variants[module_id] = seen_variants
        title_keys[module_id] = seen_title_keys
        raw_commands = module.get('commands', [])
        if isinstance(raw_commands, str) or not isinstance(raw_commands, list):
            print(f'gen-tla-catalog: module {module_id} commands must be a list', file=sys.stderr)
            return 2
        seen_commands = set()
        for item in raw_commands:
            if isinstance(item, dict):
                found, cid = first_present(item, ('id', 'name', 'command'))
                if not found or not isinstance(cid, str):
                    print(f'gen-tla-catalog: module {module_id} has a command dict without a string id', file=sys.stderr)
                    return 2
            elif isinstance(item, str):
                cid = item
            else:
                print(f'gen-tla-catalog: module {module_id} has a non-string command', file=sys.stderr)
                return 2
            if cid == '' or cid in seen_commands:
                print(f'gen-tla-catalog: module {module_id} has an empty or duplicate command id', file=sys.stderr)
                return 2
            seen_commands.add(cid)
        commands[module_id] = seen_commands
        if 'server' in module and not isinstance(module.get('server', {}), dict):
            print(f'gen-tla-catalog: module {module_id} server must be a table', file=sys.stderr)
            return 2
        raw_migrations = module.get('migrations', [])
        if isinstance(raw_migrations, str) or not isinstance(raw_migrations, list):
            print(f'gen-tla-catalog: module {module_id} migrations must be a list', file=sys.stderr)
            return 2
        seen_versions = set()
        for entry in raw_migrations:
            if not isinstance(entry, dict) or 'version' not in entry:
                print(f'gen-tla-catalog: module {module_id} has a migration without a dict version', file=sys.stderr)
                return 2
            version = entry['version']
            if isinstance(version, bool) or not isinstance(version, (str, int)) or (isinstance(version, int) and not (-9223372036854775808 <= version <= 9223372036854775807)):
                print(f'gen-tla-catalog: module {module_id} has a migration version that is not string or integer', file=sys.stderr)
                return 2
            if str(version) in seen_versions:
                print(f'gen-tla-catalog: module {module_id} has a duplicate migration version', file=sys.stderr)
                return 2
            seen_versions.add(str(version))
        migrations[module_id] = seen_versions
        if 'experimental' in module and not isinstance(module['experimental'], bool):
            print(f'gen-tla-catalog: module {module_id} experimental must be a boolean', file=sys.stderr)
            return 2
        if not isinstance(module.get('tier', 'addable'), str):
            print(f'gen-tla-catalog: module {module_id} tier must be a string', file=sys.stderr)
            return 2
        tiers[module_id] = canonical_tier(module.get('tier', 'addable'))
        if tiers[module_id] not in ('core', 'standard', 'addable', 'experimental'):
            print(f'gen-tla-catalog: module {module_id} has unknown tier {tiers[module_id]!r}', file=sys.stderr)
            return 2
        if module.get('experimental') and tiers[module_id] == 'addable':
            tiers[module_id] = 'experimental'
        requires_list = modeled_vec(module, 'requires')
        conflicts_list = modeled_vec(module, 'conflicts')
        if requires_list is None or conflicts_list is None:
            print(f'gen-tla-catalog: module {module_id} requires/conflicts must be strings or integers', file=sys.stderr)
            return 2
        requires[module_id] = set(requires_list)
        conflicts[module_id] = set(conflicts_list)
        for dep_id in requires[module_id] | conflicts[module_id]:
            if dep_id not in module_set and dep_id in feature_to_id:
                print(f'gen-tla-catalog: module {module_id} references {dep_id} by feature alias; use the module id', file=sys.stderr)
                return 2
        platforms_list = modeled_vec(module, 'platforms')
        if platforms_list is None:
            print(f'gen-tla-catalog: module {module_id} platforms must be strings or integers', file=sys.stderr)
            return 2
        platforms[module_id] = {ascii_lower(rust_trim(entry)) for entry in platforms_list}
        platform_vocab = {'any', '*', 'all', 'wasm', 'web', 'wasm-only', 'wasm-stub', 'native', 'desktop', 'native-only', 'not-wasm', 'not-web'}
        for entry in platforms[module_id]:
            if ascii_lower(rust_trim(entry)).removeprefix('!') not in platform_vocab:
                print(f'gen-tla-catalog: module {module_id} has platform entry {entry!r} outside the catalog vocabulary', file=sys.stderr)
                return 2
        locales_list = modeled_vec(module, 'locales')
        assets_list = modeled_vec(module, 'assets')
        if locales_list is None or assets_list is None:
            print(f'gen-tla-catalog: module {module_id} locales/assets must be strings or integers', file=sys.stderr)
            return 2
        locales[module_id] = set(locales_list)
        normalized_assets = set()
        for pattern in assets_list:
            normalized = normalize_asset_pattern(pattern)
            if normalized is None:
                print(f'gen-tla-catalog: module {module_id} has an invalid asset pattern {pattern!r}', file=sys.stderr)
                return 2
            normalized_assets.add(normalized)
        assets[module_id] = normalized_assets
        server = module.get('server', {})
        server_name = None
        if isinstance(server, dict) and server:
            crate_found, crate_name = first_present(server, ('crate', 'crate_name', 'name'))
            protocol_found, protocol = first_present(server, ('protocol', 'protocol_crate'))
            recipe_found, recipe = first_present(server, ('recipe', 'command'))
            for found, value in ((crate_found, crate_name), (protocol_found, protocol), (recipe_found, recipe)):
                if found and not isinstance(value, str):
                    print(f'gen-tla-catalog: module {module_id} server fields must be strings', file=sys.stderr)
                    return 2
            if crate_found or protocol_found or recipe_found:
                server_name = crate_name if crate_found else module_id
        servers[module_id] = {server_name} if server_name is not None else set()
        if platform_allows(sorted(platforms[module_id]), 'linux'):
            allows_native.add(module_id)
        if platform_allows(sorted(platforms[module_id]), 'wasm'):
            allows_wasm.add(module_id)
    core_ids = {module_id for module_id in modules if tiers[module_id] == 'core'}
    closure = {module_id: closure_strict(module_id, requires, module_set) for module_id in modules}
    def resolve(requested):
        base = (set(requested) | core_ids) & module_set
        resolved = set(base)
        for module_id in base:
            resolved |= closure.get(module_id, set())
        return resolved & module_set
    preset_requested = {
        'minimal': set(core_ids),
        'standard': {module_id for module_id in modules if tiers[module_id] in ('core', 'standard')},
        'full': set(module_set),
    }
    preset_resolved = {preset: resolve(requested) for preset, requested in preset_requested.items()}
    invariants = [
        'TypeOK',
        'TierKnown',
        'CoreIdsMatchTier',
        'NoUnknownRequires',
        'NoUnknownConflicts',
        'NoSelfConflict',
        'ClosureSubsetModules',
        'ClosureContainsRequires',
        'ClosureTransitive',
        'ClosureFixpoint',
        'AcyclicRequires',
        'PresetRequestedMinimal',
        'PresetRequestedStandard',
        'PresetRequestedFull',
        'PresetResolvedIsClosure',
        'PresetRequiresClosed',
        'PresetCorePresent',
        'PresetConflictFree',
        'PresetSubsetChain',
        'FullResolvedAll',
        'EveryPageInFull',
        'HostsDisjoint',
        'VariantsDisjoint',
        'CommandsDisjoint',
        'LocalesDisjoint',
        'AssetsDisjoint',
        'TitleKeysDisjoint',
        'MigrationsDisjoint',
        'PlatformFlagsMatchCalc',
        'MinimalWasmRunnable',
        'NativeOnlyNotInWasmMinimal',
        'ServersDisjoint',
    ]
    parts = []
    parts.append('---- MODULE ModuleCatalog ----')
    parts.append('EXTENDS Naturals')
    parts.append('VARIABLE tick')
    parts.append('Modules == ' + tla_set(modules))
    parts.append('Presets == ' + tla_set(preset_requested.keys()))
    parts.append('CoreIds == ' + tla_set(core_ids))
    parts.append(tla_fn_value('TierOf', tiers, 'Modules', 'm', ''))
    parts.append(tla_fn_set('ReqOf', requires, 'Modules', 'm'))
    parts.append(tla_fn_set('ConflictOf', conflicts, 'Modules', 'm'))
    parts.append(tla_fn_set('PlatformsOf', platforms, 'Modules', 'm'))
    parts.append(tla_fn_bool('AllowsNative', allows_native, 'Modules'))
    parts.append(tla_fn_bool('AllowsWasm', allows_wasm, 'Modules'))
    parts.append(tla_fn_set('HostOf', hosts, 'Modules', 'm'))
    parts.append(tla_fn_set('VariantOf', variants, 'Modules', 'm'))
    parts.append(tla_fn_set('TitleKeyOf', title_keys, 'Modules', 'm'))
    parts.append(tla_fn_set('CmdOf', commands, 'Modules', 'm'))
    parts.append(tla_fn_set('LocaleOf', locales, 'Modules', 'm'))
    parts.append(tla_fn_set('AssetOf', assets, 'Modules', 'm'))
    parts.append(tla_fn_set('MigOf', migrations, 'Modules', 'm'))
    parts.append(tla_fn_set('SrvOf', servers, 'Modules', 'm'))
    parts.append(tla_fn_set('ClosureOf', closure, 'Modules', 'm'))
    parts.append(tla_fn_set('PresetReqOf', preset_requested, 'Presets', 'p'))
    parts.append(tla_fn_set('PresetResOf', preset_resolved, 'Presets', 'p'))
    logic = '''AllHosts == UNION {HostOf[m] : m \\in Modules}
FullHosts == UNION {HostOf[m] : m \\in PresetResOf["full"]}
SymConflictOf(m) == ConflictOf[m] \\union {x \\in Modules : m \\in ConflictOf[x]}
Resolve(S) == (S \\union CoreIds \\union UNION {ClosureOf[m] : m \\in ((S \\union CoreIds) \\cap Modules)}) \\cap Modules
NativeOnlyModules == {m \\in Modules : AllowsNative[m] /\\ ~AllowsWasm[m]}
WasmOkModules == {m \\in Modules : AllowsWasm[m]}
WasmPosOf(m) == \\E e \\in PlatformsOf[m] : e \\in {"any", "*", "all", "wasm", "web", "wasm-only", "wasm-stub"}
WasmNegOf(m) == \\E e \\in PlatformsOf[m] : e \\in {"!wasm", "!web", "!wasm-only", "!wasm-stub", "!any", "!*", "!all"}
NativePosOf(m) == \\E e \\in PlatformsOf[m] : e \\in {"any", "*", "all", "native", "desktop", "native-only", "not-wasm", "not-web"}
NativeNegOf(m) == \\E e \\in PlatformsOf[m] : e \\in {"!native", "!desktop", "!native-only", "!not-wasm", "!not-web", "!any", "!*", "!all"}
AllowsWasmCalc(m) == ~WasmNegOf(m) /\\ (PlatformsOf[m] = {} \\/ WasmPosOf(m) \\/ (\\A e \\in PlatformsOf[m] : e \\in {"!wasm", "!web", "!wasm-only", "!wasm-stub", "!any", "!*", "!all", "!native", "!desktop", "!native-only", "!not-wasm", "!not-web"}))
AllowsNativeCalc(m) == ~NativeNegOf(m) /\\ (PlatformsOf[m] = {} \\/ NativePosOf(m) \\/ (\\A e \\in PlatformsOf[m] : e \\in {"!wasm", "!web", "!wasm-only", "!wasm-stub", "!any", "!*", "!all", "!native", "!desktop", "!native-only", "!not-wasm", "!not-web"}))
Init == tick = 0
Next == UNCHANGED tick
Spec == Init /\\ [][Next]_tick
TypeOK == tick = 0
TierKnown == \\A m \\in Modules : TierOf[m] \\in {"core", "standard", "addable", "experimental"}
CoreIdsMatchTier == CoreIds = {m \\in Modules : TierOf[m] = "core"}
NoUnknownRequires == \\A m \\in Modules : ReqOf[m] \\subseteq Modules
NoUnknownConflicts == \\A m \\in Modules : ConflictOf[m] \\subseteq Modules
NoSelfConflict == \\A m \\in Modules : m \\notin ConflictOf[m]
ClosureSubsetModules == \\A m \\in Modules : ClosureOf[m] \\subseteq Modules
ClosureContainsRequires == \\A m \\in Modules : ReqOf[m] \\subseteq ClosureOf[m]
ClosureTransitive == \\A m \\in Modules : \\A x \\in ClosureOf[m] : ClosureOf[x] \\subseteq ClosureOf[m]
ClosureFixpoint == \\A m \\in Modules : ClosureOf[m] = ReqOf[m] \\union UNION {ClosureOf[x] : x \\in (ReqOf[m] \\cap Modules)}
AcyclicRequires == \\A m \\in Modules : m \\notin ClosureOf[m]
PresetRequestedMinimal == PresetReqOf["minimal"] = CoreIds
PresetRequestedStandard == PresetReqOf["standard"] = {m \\in Modules : TierOf[m] \\in {"core", "standard"}}
PresetRequestedFull == PresetReqOf["full"] = Modules
PresetResolvedIsClosure == \\A p \\in Presets : PresetResOf[p] = Resolve(PresetReqOf[p])
PresetRequiresClosed == \\A p \\in Presets : \\A m \\in PresetResOf[p] : ({m} \\union ClosureOf[m]) \\subseteq PresetResOf[p]
PresetCorePresent == \\A p \\in Presets : CoreIds \\subseteq PresetResOf[p]
PresetConflictFree == \\A p \\in Presets : \\A m \\in PresetResOf[p] : SymConflictOf(m) \\cap PresetResOf[p] = {}
PresetSubsetChain == PresetResOf["minimal"] \\subseteq PresetResOf["standard"] /\\ PresetResOf["standard"] \\subseteq PresetResOf["full"]
FullResolvedAll == PresetResOf["full"] = Modules
EveryPageInFull == AllHosts = FullHosts
HostsDisjoint == \\A a \\in Modules : \\A b \\in Modules : a # b => HostOf[a] \\cap HostOf[b] = {}
VariantsDisjoint == \\A a \\in Modules : \\A b \\in Modules : a # b => VariantOf[a] \\cap VariantOf[b] = {}
CommandsDisjoint == \\A a \\in Modules : \\A b \\in Modules : a # b => CmdOf[a] \\cap CmdOf[b] = {}
LocalesDisjoint == \\A a \\in Modules : \\A b \\in Modules : a # b => LocaleOf[a] \\cap LocaleOf[b] = {}
AssetsDisjoint == \\A a \\in Modules : \\A b \\in Modules : a # b => AssetOf[a] \\cap AssetOf[b] = {}
TitleKeysDisjoint == \\A a \\in Modules : \\A b \\in Modules : a # b => TitleKeyOf[a] \\cap TitleKeyOf[b] = {}
MigrationsDisjoint == \\A a \\in Modules : \\A b \\in Modules : a # b => MigOf[a] \\cap MigOf[b] = {}
PlatformFlagsMatchCalc == \\A m \\in Modules : AllowsWasm[m] = AllowsWasmCalc(m) /\\ AllowsNative[m] = AllowsNativeCalc(m)
MinimalWasmRunnable == PresetResOf["minimal"] \\subseteq WasmOkModules
NativeOnlyNotInWasmMinimal == NativeOnlyModules \\cap PresetResOf["minimal"] = {}
ServersDisjoint == \\A a \\in Modules : \\A b \\in Modules : a # b => SrvOf[a] \\cap SrvOf[b] = {}
===='''
    parts.append(logic)
    tla_text = '\n'.join(parts) + '\n'
    cfg_lines = ['SPECIFICATION Spec', 'CHECK_DEADLOCK TRUE']
    for invariant in invariants:
        cfg_lines.append('INVARIANT ' + invariant)
    cfg_text = '\n'.join(cfg_lines) + '\n'
    tla_path = root / 'docs' / 'tla' / 'ModuleCatalog.tla'
    cfg_path = root / 'docs' / 'tla' / 'ModuleCatalog.cfg'
    if check:
        drift = []
        if not tla_path.exists() or tla_path.read_text() != tla_text:
            drift.append(str(tla_path.relative_to(root)))
        if not cfg_path.exists() or cfg_path.read_text() != cfg_text:
            drift.append(str(cfg_path.relative_to(root)))
        if drift:
            print('drift: ' + ', '.join(drift), file=sys.stderr)
            return 1
        return 0
    tla_path.write_text(tla_text)
    cfg_path.write_text(cfg_text)
    return 0


if __name__ == '__main__':
    sys.exit(main())
