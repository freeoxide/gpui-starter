# web: the marketing site and user guide

An Astro site, separate from the desktop app. Use `bun` and `bunx`, never `npm`
or `npx`.

## Inputs

- `src/content/docs/`: the public user guide. Check each claim against `../src`.
- `src/content/blog/` and `src/content/faq/`.
- `messages/`: interface text for each language.
- `node_modules/@hmziqrs/`: the design kit. Read-only.
- `../.agents/skills/brand-ui/SKILL.md`: load it before UI work.

## Process

Look for a kit component before writing one:
`bunx --bun hmziq-brand find "<need>" --compact`, then
`bunx --bun hmziq-brand show <Name> --props`.

## Outputs

`dist/`, which is not committed. A push to `master` deploys it.

## Check

`bun run` each of `lint`, `fmt:check`, `check-types`, `build`, `brand:check`,
`i18n:check`, `doctor` and `test`.
