import type { LegalDocument } from "@hmziqrs/brand-core/legal-page";

const repo = "https://github.com/freeoxide/gpui-starter";
const history = "https://github.com/freeoxide/gpui-starter/commits/master/web/src/lib/legal.ts";

export const privacy: LegalDocument = {
  title: "Privacy Policy.",
  accent: "Policy.",
  updated: "2026-12-21",
  lede: "We use Google Analytics (via Firebase) for basic page-view stats with anonymized IPs and nothing else. This page spells out the details, covers what the website and desktop app each do, and lists your rights.",
  sections: [
    {
      id: "scope",
      title: "Scope",
      blocks: [
        [
          "p",
          "This policy covers two things: **the gpui-starter website** at `gpui-starter.freeoxide.com` and the gpui-starter desktop application.",
        ],
        [
          "p",
          "The **default build** runs locally on your machine and sends no telemetry. At startup it requests `https://example.com` to check the network connection. Optional features such as `updater`, `telemetry`/`otlp`, and WebSocket collaboration are feature-gated and opt-in depending on what an app author enables.",
        ],
      ],
    },
    {
      id: "data-we-collect",
      title: "Data we collect",
      blocks: [
        [
          "p",
          "The website uses **Google Analytics** (via Firebase) to understand basic usage patterns. It automatically collects:",
        ],
        [
          "ul",
          [
            "Page views (URL, title, referrer)",
            "Device info (browser, OS, screen resolution)",
            "Anonymized IP address (last octet zeroed out)",
            "Session duration and engagement metrics",
          ],
        ],
        [
          "p",
          "Google Analytics (via Firebase) uses first-party analytics cookies and storage (`_ga*`). We do not collect names, emails, or any personally identifiable information. The default desktop build sends no telemetry.",
        ],
      ],
    },
    {
      id: "data-we-dont",
      title: "Data we don't collect",
      blocks: [
        [
          "ul",
          [
            "Name, email, or any other personally identifiable information",
            "Cross-site trackers or third-party ad pixels",
            "Any telemetry from the default desktop build (feature-gated `updater`, `telemetry`/`otlp`, and WebSocket features only run when an app author enables them)",
          ],
        ],
      ],
    },
    {
      id: "third-party",
      title: "Third-party services",
      blocks: [
        ["p", "The site loads the following external resources:"],
        [
          "defs",
          [
            [
              "Google Analytics (via Firebase)",
              "We use Firebase Analytics to collect anonymized page-view data. The Firebase SDK is loaded from `gstatic.com`. Their privacy practices are documented in the [Google Privacy Policy](https://policies.google.com/privacy).",
            ],
            ["Fonts", "Fonts are served from this site. No font CDN is contacted."],
            [
              "GitHub",
              "Links to [github.com](https://github.com/freeoxide/gpui-starter) take you off this site. GitHub's own privacy policy applies once you arrive there. The download page requests public release and build data from `api.github.com`, so GitHub receives the visitor's IP address.",
            ],
          ],
        ],
      ],
    },
    {
      id: "your-rights",
      title: "Your rights",
      blocks: [
        [
          "p",
          "Regulations like GDPR (EU/EEA) and CCPA (California) give you the right to access, correct, and delete your personal data. Our analytics collection is limited to anonymized, aggregate data, so we hold no personal data to return or delete. You can opt out of Google Analytics using the [Google Analytics opt-out browser add-on](https://tools.google.com/dlpage/gaoptout). If that ever changes, this page will say so.",
        ],
      ],
    },
    {
      id: "changes",
      title: "Changes to this policy",
      blocks: [
        [
          "p",
          `If we make material changes, the "last updated" date at the top of this page will change. Every revision is tracked in the repo, so you can [view the full edit history](${history}).`,
        ],
      ],
    },
    {
      id: "contact",
      title: "Contact",
      blocks: [
        [
          "p",
          `Questions or takedown requests? Open an [issue on GitHub](${repo}/issues). That is the fastest way to reach us and it creates a public record we can act on promptly.`,
        ],
      ],
    },
  ],
  close: { label: "Open an issue", href: `${repo}/issues`, external: true },
};

export const terms: LegalDocument = {
  title: "Terms of Use.",
  accent: "Use.",
  updated: "2026-12-22",
  lede: "gpui-starter is free, open source under the MIT license, and provided as-is with no warranty. You own what you build. Keep the license notice intact and respect the licenses of bundled dependencies.",
  sections: [
    {
      id: "acceptance",
      title: "Acceptance",
      blocks: [
        [
          "p",
          "By using gpui-starter or browsing this website, you agree to these terms. If you disagree with any part, stop using the software and close the site.",
        ],
      ],
    },
    {
      id: "software",
      title: "The software",
      blocks: [
        [
          "p",
          `gpui-starter is released under the **MIT License**. The full text lives in the [LICENSE file](${repo}/blob/master/LICENSE) in the repository. You can:`,
        ],
        [
          "ul",
          [
            "Use the software for any purpose, commercial or non-commercial",
            "Modify, fork, and redistribute it",
            "Bundle it into your own products",
            "Sell copies of it (with the MIT license preserved)",
          ],
        ],
        [
          "p",
          "The only requirement: include the copyright notice and license text in any copies or substantial portions you redistribute.",
        ],
      ],
    },
    {
      id: "no-warranty",
      title: "No warranty",
      blocks: [
        [
          "caps",
          "As-is",
          'THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE, AND NON-INFRINGEMENT.',
        ],
        [
          "p",
          "In plain terms: this is a solo-maintained project. I ship working code and fix bugs when I can, but there are no guarantees it will work for your setup, stay bug-free, or receive updates indefinitely. Test before relying on it for anything important.",
        ],
      ],
    },
    {
      id: "third-party-deps",
      title: "Third-party dependencies",
      blocks: [
        ["p", "gpui-starter builds on these open-source projects:"],
        [
          "defs",
          [
            ["GPUI", "Zed Industries, GPU-accelerated UI", "https://github.com/zed-industries/gpui"],
            ["GPUI Kit", "Longbridge, UI component library", "https://github.com/longbridge/gpui-kit"],
            ["rust-i18n", "YAML localization for Rust", "https://crates.io/crates/rust-i18n"],
            ["koruma", "Composable validation with derive macros", "https://github.com/stayhydated/koruma"],
          ],
        ],
      ],
    },
    {
      id: "responsibilities",
      title: "Your responsibilities",
      blocks: [
        ["p", "If you use gpui-starter, you agree to:"],
        [
          "ul",
          [
            "Own what you build. Your code is your responsibility",
            "Not use it for anything illegal",
            "Respect the licenses of dependencies you bundle",
            "Understand this is maintained by an independent developer, not a company",
          ],
        ],
      ],
    },
    {
      id: "trademarks",
      title: "Trademarks",
      blocks: [
        [
          "p",
          "GPUI is developed by Zed Industries, Inc. **gpui-starter is an independent open-source project.** It has no affiliation with, endorsement from, or sponsorship by Zed Industries. All other trademarks belong to their respective owners.",
        ],
      ],
    },
    {
      id: "modifications",
      title: "Modifications",
      blocks: [
        [
          "p",
          `These terms may change. Material updates bump the "last updated" date at the top. This page is open source, so every revision is auditable in the [git history](${history}). Using the software or site after a change means you accept the updated terms.`,
        ],
      ],
    },
    {
      id: "governing-law",
      title: "Governing law",
      blocks: [
        [
          "p",
          "These terms are governed by the laws of the maintainer's primary jurisdiction. If any provision is found unenforceable, the rest stays in effect. These terms do not limit any rights you have under mandatory consumer protection laws in your own jurisdiction.",
        ],
      ],
    },
    {
      id: "contact",
      title: "Contact",
      blocks: [
        [
          "p",
          `Got legal or licensing questions? Open an [issue on GitHub](${repo}/issues) or reach out via the channels on [hmziq.rs](https://hmziq.rs).`,
        ],
      ],
    },
  ],
  close: { label: "View source on GitHub", href: repo, external: true },
};
