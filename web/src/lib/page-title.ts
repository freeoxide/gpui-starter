import site from "../site";

export const pageTitle = (title: string): string => (title.includes(site.name) ? title : `${title} · ${site.name}`);
