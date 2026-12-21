interface ThemeFile {
  themes: { name: string; colors: Record<string, string> }[];
}

const files = import.meta.glob<ThemeFile>("../../../themes/*.json", { eager: true, import: "default" });

export const themes = Object.values(files).flatMap(({ themes: [theme] }) =>
  theme
    ? [
        {
          name: theme.name,
          style: [
            ["--app-bg", theme.colors.background],
            ["--app-fg", theme.colors.foreground],
            ["--app-border", theme.colors.border],
            ["--app-accent", theme.colors["accent.background"]],
            ["--app-primary", theme.colors["primary.background"]],
            ["--app-on-primary", theme.colors["primary.foreground"]],
          ]
            .filter(([, value]) => value)
            .map(([key, value]) => `${key}:${value}`)
            .join(";"),
        },
      ]
    : [],
);
