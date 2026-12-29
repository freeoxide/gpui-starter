interface ThemeFile {
  themes: { name: string; mode: "dark" | "light"; colors: Record<string, string> }[];
}

const files = import.meta.glob<ThemeFile>("#repo/themes/*.json", { eager: true, import: "default" });

const tokens = [
  ["--background", "background"],
  ["--foreground", "foreground"],
  ["--border", "border"],
  ["--muted-foreground", "muted.foreground"],
  ["--primary", "primary.background"],
  ["--primary-foreground", "primary.foreground"],
  ["--destructive", "base.red"],
  ["--app-bar", "title_bar.background"],
] as const;

export const themeCount = Object.values(files).reduce((total, { themes: variants }) => total + variants.length, 0);

export const themes = Object.values(files).flatMap(({ themes: [theme] }) => {
  if (!theme) return [];
  const { name, mode, colors } = theme;
  const style = tokens.flatMap(([token, key]) => (colors[key] ? [`${token}:${colors[key]}`] : [])).join(";");
  return [{ name, mode, style }];
});

export type AppTheme = (typeof themes)[number];
