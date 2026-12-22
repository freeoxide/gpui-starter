import type { ImageMetadata } from "astro";

const files = import.meta.glob<ImageMetadata>("../assets/app/**/*.webp", { eager: true, import: "default" });

export function shot(name: string): ImageMetadata {
  const image = files[`../assets/app/${name}.webp`];
  if (!image) throw new Error(`No app screenshot named ${name}.`);
  return image;
}
