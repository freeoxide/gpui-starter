import { describe, expect, test } from "bun:test";
import { showsPopup } from "../src/lib/promo";

describe("showsPopup", () => {
  test("shows on one in four page views", () => {
    const rolls = Array.from({ length: 100 }, (_, i) => i / 100);
    expect(rolls.filter((roll) => showsPopup(roll, false))).toHaveLength(25);
  });

  test("stays closed after a visitor dismisses it", () => {
    expect(showsPopup(0, true)).toBe(false);
  });
});
