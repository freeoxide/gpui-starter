import { shot } from "./shots";

interface ThemeFile {
  themes: { name: string; colors: Record<string, string> }[];
}

const files = import.meta.glob<ThemeFile>("../../../themes/*.json", { eager: true, import: "default" });

const paint = (property: string, color: string | undefined) => (color ? `${property}:${color};` : "");

export const themes = Object.entries(files).flatMap(
  ([
    path,
    {
      themes: [theme],
    },
  ]) => {
    if (!theme) return [];
    const { name, colors } = theme;
    const id = path.slice(path.lastIndexOf("/") + 1, -".json".length);
    const swatch = paint("background-color", colors.background) + paint("border-color", colors.border);
    return [
      { id, name, swatch, dot: paint("background-color", colors["primary.background"]), image: shot(`themes/${id}`) },
    ];
  },
);
