export const promo = {
  label: "Also by hmziq",
  feed: "/promo/feed.json",
  script: "/promo/embed.min.js",
  exclude: "free-oxide,claude-multi",
} as const;

const popupOneInViews = 4;

export const popupDelayMs = 5000;
export const popupDismissedKey = "promo-popup-dismissed";

export const showsPopup = (roll: number, dismissed: boolean): boolean => !dismissed && roll < 1 / popupOneInViews;
