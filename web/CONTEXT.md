# web: the marketing site and user guide

An Astro site, separate from the desktop app. Use `bun` and `bunx`, never `npm`
or `npx`.

## Inputs

- `src/content/docs/`: the public user guide. Check each claim against `../src`.
- `src/content/blog/` and `src/content/faq/`.
- `messages/`: interface text for each language.
- `src/assets/app/`: real generator output. The app previews are HTML in
  `src/components/home/AppWindow.astro` and take their colors from `themes/`.
  Replace them with new captures, never with mock-ups.
- `../src`, `../locales`, `../themes`, `../modules.toml` and `../CHANGELOG.md`:
  the build reads excerpts, theme colors, the module list and the version from
  them. Import them through `#repo/`, not `../`.
- `node_modules/@hmziqrs/`: the design kit. Read-only.
- `../.agents/skills/brand-ui/SKILL.md`: load it before UI work.

## Process

Look for a kit component before writing one:
`bunx --bun hmziq-brand find "<need>" --compact`, then
`bunx --bun hmziq-brand show <Name> --props`.

## Outputs

`dist/`, which is not committed. A push to `master` deploys it.

## Check

`bun run` each of `fmt:check`, `lint`, `typecheck`, `build`, `brand:check`,
`i18n:check`, `doctor` and `test`.

`typecheck` reports errors only in files git lists here. The kit 0.7.0 `.astro`
sources fail `noUncheckedIndexedAccess`, which this site keeps on.
