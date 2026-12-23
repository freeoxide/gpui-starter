import { createI18nMiddleware } from "#brand/i18n/middleware.ts";
import { paraglideMiddleware } from "$paraglide/server.js";

export const onRequest = createI18nMiddleware({ paraglide: paraglideMiddleware });
