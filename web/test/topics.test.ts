import { describe, expect, test } from "bun:test";
import { slugOf, tagPath, topicOf, topicPath } from "../src/lib/topics";

describe("slugOf", () => {
  test("maps C++ to cpp", () => {
    expect(slugOf("C++")).toBe("cpp");
  });

  test("maps CI/CD to ci-cd", () => {
    expect(slugOf("CI/CD")).toBe("ci-cd");
  });

  test("maps Native Shell to native-shell", () => {
    expect(slugOf("Native Shell")).toBe("native-shell");
  });
});

describe("topicOf", () => {
  test("files comparison tags and -vs- slugs under Comparisons", () => {
    expect(topicOf("gpui-vs-mygo", ["Go", "GPUI", "comparison", "MyGo"])).toBe("Comparisons");
    expect(topicOf("migrating-electron-to-rust", ["Electron", "Rust", "migration"])).toBe("Comparisons");
  });

  test("checks comparison before the integrating- and building- prefixes", () => {
    expect(topicOf("integrating-x", ["comparison"])).toBe("Comparisons");
  });

  test("files tutorial tags under Tutorials", () => {
    expect(topicOf("hello-world-gpui-tutorial", ["GPUI", "tutorial", "beginner"])).toBe("Tutorials");
  });

  test("checks tutorial before the building- prefix", () => {
    expect(topicOf("building-x", ["tutorial"])).toBe("Tutorials");
  });

  test("files integrating- slugs under Integrations", () => {
    expect(topicOf("integrating-serde-rust-serialization", ["Rust", "serde", "serialization"])).toBe("Integrations");
  });

  test("files building- slugs under Building apps", () => {
    expect(topicOf("building-note-taking-app-rust", ["Rust", "notes", "desktop"])).toBe("Building apps");
  });

  test("files production tags under Production", () => {
    expect(topicOf("rust-desktop-security-guide", ["Rust", "security", "guide"])).toBe("Production");
  });

  test("falls back to Architecture", () => {
    expect(topicOf("rust-gui-best-practices-2026", ["Rust", "GUI", "best-practices"])).toBe("Architecture");
  });
});

describe("path helpers", () => {
  test("builds tag and topic paths from slugs", () => {
    expect(tagPath("C++")).toBe("/tags/cpp/");
    expect(topicPath("Building apps")).toBe("/category/building-apps/");
  });
});
