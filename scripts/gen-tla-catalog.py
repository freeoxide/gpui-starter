#!/usr/bin/env python3
import sys
import tomllib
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


def platform_matches(entry, current):
    value = entry.strip().lower()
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
        entry = str(raw).strip().lower()
        if entry.startswith('!'):
            if platform_matches(entry[1:], current):
                return False
        else:
            positive.append(entry)
    if not positive:
        return True
    return any(platform_matches(entry, current) for entry in positive)


def canonical_tier(raw):
    value = str(raw).strip().lower().replace('_', '-')
    if value == 'core':
        return 'core'
    if value == 'standard':
        return 'standard'
    if value in ('addable', 'supported', 'supported-add', 'feature'):
        return 'addable'
    if value in ('experimental', 'showcase', 'showcase-only'):
        return 'experimental'
    return value


def command_id(entry):
    if isinstance(entry, dict):
        for key in ('id', 'name', 'command'):
            if key in entry:
                return str(entry[key])
        return ''
    return str(entry)


def migration_id(entry):
    if isinstance(entry, dict):
        return str(entry.get('version', '')) + ':' + str(entry.get('name', ''))
    return str(entry)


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
    tiers = {}
    requires = {}
    conflicts = {}
    platforms = {}
    hosts = {}
    variants = {}
    commands = {}
    locales = {}
    assets = {}
    migrations = {}
    servers = {}
    allows_native = set()
    allows_wasm = set()
    for module_id in modules:
        module = raw_modules[module_id]
        tiers[module_id] = canonical_tier(module.get('tier', 'addable'))
        requires[module_id] = {str(item) for item in module.get('requires', [])}
        conflicts[module_id] = {str(item) for item in module.get('conflicts', [])}
        platforms[module_id] = {str(item) for item in module.get('platforms', [])}
        page_list = module.get('pages', [])
        hosts[module_id] = {str(page.get('host', '')) for page in page_list if isinstance(page, dict) and page.get('host')}
        variants[module_id] = {str(page.get('variant', '')) for page in page_list if isinstance(page, dict) and page.get('variant')}
        commands[module_id] = {command_id(item) for item in module.get('commands', []) if command_id(item)}
        locales[module_id] = {str(item) for item in module.get('locales', [])}
        assets[module_id] = {str(item) for item in module.get('assets', [])}
        migrations[module_id] = {migration_id(item) for item in module.get('migrations', [])}
        server = module.get('server', {})
        if isinstance(server, dict) and server:
            servers[module_id] = {str(server.get('crate', 'present'))}
        else:
            servers[module_id] = set()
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
        'LockedIsCore',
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
        'MigrationsDisjoint',
        'PlatformFlagsMatchCalc',
        'NativeOnlyDisjointWasm',
        'MinimalWasmRunnable',
        'NativeOnlyNotInWasmMinimal',
        'WasmFullExcludesNativeOnly',
    ]
    parts = []
    parts.append('---- MODULE ModuleCatalog ----')
    parts.append('EXTENDS Naturals')
    parts.append('VARIABLE tick')
    parts.append('Modules == ' + tla_set(modules))
    parts.append('Presets == ' + tla_set(preset_requested.keys()))
    parts.append('CoreIds == ' + tla_set(core_ids))
    parts.append('LockedIds == CoreIds')
    parts.append(tla_fn_value('TierOf', tiers, 'Modules', 'm', ''))
    parts.append(tla_fn_set('ReqOf', requires, 'Modules', 'm'))
    parts.append(tla_fn_set('ConflictOf', conflicts, 'Modules', 'm'))
    parts.append(tla_fn_set('PlatformsOf', platforms, 'Modules', 'm'))
    parts.append(tla_fn_bool('AllowsNative', allows_native, 'Modules'))
    parts.append(tla_fn_bool('AllowsWasm', allows_wasm, 'Modules'))
    parts.append(tla_fn_set('HostOf', hosts, 'Modules', 'm'))
    parts.append(tla_fn_set('VariantOf', variants, 'Modules', 'm'))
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
AllowsWasmCalc(m) == ~WasmNegOf(m) /\\ (PlatformsOf[m] = {} \\/ WasmPosOf(m) \\/ (\\A e \\in PlatformsOf[m] : e \\in {"!wasm", "!web", "!wasm-only", "!wasm-stub", "!any", "!*", "!all"}))
AllowsNativeCalc(m) == ~NativeNegOf(m) /\\ (PlatformsOf[m] = {} \\/ NativePosOf(m) \\/ (\\A e \\in PlatformsOf[m] : e \\in {"!native", "!desktop", "!native-only", "!not-wasm", "!not-web", "!any", "!*", "!all"}))
Init == tick = 0
Next == UNCHANGED tick
Spec == Init /\\ [][Next]_tick
TypeOK == tick = 0
TierKnown == \\A m \\in Modules : TierOf[m] \\in {"core", "standard", "addable", "experimental"}
CoreIdsMatchTier == CoreIds = {m \\in Modules : TierOf[m] = "core"}
LockedIsCore == LockedIds = CoreIds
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
MigrationsDisjoint == \\A a \\in Modules : \\A b \\in Modules : a # b => MigOf[a] \\cap MigOf[b] = {}
PlatformFlagsMatchCalc == \\A m \\in Modules : AllowsWasm[m] = AllowsWasmCalc(m) /\\ AllowsNative[m] = AllowsNativeCalc(m)
NativeOnlyDisjointWasm == NativeOnlyModules \\cap WasmOkModules = {}
MinimalWasmRunnable == PresetResOf["minimal"] \\subseteq WasmOkModules
NativeOnlyNotInWasmMinimal == NativeOnlyModules \\cap PresetResOf["minimal"] = {}
WasmFullExcludesNativeOnly == {m \\in PresetResOf["full"] : AllowsWasm[m]} \\cap NativeOnlyModules = {}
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
