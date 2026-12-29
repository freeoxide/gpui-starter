import type { LegalDocument, LegalDocumentSection } from "@hmziqrs/brand-core/legal-page";
import { site_legal_acceptance_body } from "$paraglide/messages/site_legal_acceptance_body.js";
import { site_legal_acceptance_title } from "$paraglide/messages/site_legal_acceptance_title.js";
import { site_legal_changes_body } from "$paraglide/messages/site_legal_changes_body.js";
import { site_legal_changes_title } from "$paraglide/messages/site_legal_changes_title.js";
import { site_legal_collect_cookies } from "$paraglide/messages/site_legal_collect_cookies.js";
import { site_legal_collect_device } from "$paraglide/messages/site_legal_collect_device.js";
import { site_legal_collect_intro } from "$paraglide/messages/site_legal_collect_intro.js";
import { site_legal_collect_ip } from "$paraglide/messages/site_legal_collect_ip.js";
import { site_legal_collect_page_views } from "$paraglide/messages/site_legal_collect_page_views.js";
import { site_legal_collect_session } from "$paraglide/messages/site_legal_collect_session.js";
import { site_legal_collect_title } from "$paraglide/messages/site_legal_collect_title.js";
import { site_legal_contact_title } from "$paraglide/messages/site_legal_contact_title.js";
import { site_legal_deps_gpui } from "$paraglide/messages/site_legal_deps_gpui.js";
import { site_legal_deps_gpui_kit } from "$paraglide/messages/site_legal_deps_gpui_kit.js";
import { site_legal_deps_intro } from "$paraglide/messages/site_legal_deps_intro.js";
import { site_legal_deps_koruma } from "$paraglide/messages/site_legal_deps_koruma.js";
import { site_legal_deps_rust_i18n } from "$paraglide/messages/site_legal_deps_rust_i18n.js";
import { site_legal_deps_title } from "$paraglide/messages/site_legal_deps_title.js";
import { site_legal_duties_independent } from "$paraglide/messages/site_legal_duties_independent.js";
import { site_legal_duties_intro } from "$paraglide/messages/site_legal_duties_intro.js";
import { site_legal_duties_legal } from "$paraglide/messages/site_legal_duties_legal.js";
import { site_legal_duties_licenses } from "$paraglide/messages/site_legal_duties_licenses.js";
import { site_legal_duties_own } from "$paraglide/messages/site_legal_duties_own.js";
import { site_legal_duties_title } from "$paraglide/messages/site_legal_duties_title.js";
import { site_legal_governing_body } from "$paraglide/messages/site_legal_governing_body.js";
import { site_legal_governing_title } from "$paraglide/messages/site_legal_governing_title.js";
import { site_legal_modifications_body } from "$paraglide/messages/site_legal_modifications_body.js";
import { site_legal_modifications_title } from "$paraglide/messages/site_legal_modifications_title.js";
import { site_legal_not_collect_pii } from "$paraglide/messages/site_legal_not_collect_pii.js";
import { site_legal_not_collect_telemetry } from "$paraglide/messages/site_legal_not_collect_telemetry.js";
import { site_legal_not_collect_title } from "$paraglide/messages/site_legal_not_collect_title.js";
import { site_legal_not_collect_trackers } from "$paraglide/messages/site_legal_not_collect_trackers.js";
import { site_legal_privacy_accent } from "$paraglide/messages/site_legal_privacy_accent.js";
import { site_legal_privacy_close } from "$paraglide/messages/site_legal_privacy_close.js";
import { site_legal_privacy_contact_body } from "$paraglide/messages/site_legal_privacy_contact_body.js";
import { site_legal_privacy_lede } from "$paraglide/messages/site_legal_privacy_lede.js";
import { site_legal_privacy_title } from "$paraglide/messages/site_legal_privacy_title.js";
import { site_legal_rights_body } from "$paraglide/messages/site_legal_rights_body.js";
import { site_legal_rights_title } from "$paraglide/messages/site_legal_rights_title.js";
import { site_legal_scope_covers } from "$paraglide/messages/site_legal_scope_covers.js";
import { site_legal_scope_default_build } from "$paraglide/messages/site_legal_scope_default_build.js";
import { site_legal_scope_title } from "$paraglide/messages/site_legal_scope_title.js";
import { site_legal_services_analytics_body } from "$paraglide/messages/site_legal_services_analytics_body.js";
import { site_legal_services_analytics_term } from "$paraglide/messages/site_legal_services_analytics_term.js";
import { site_legal_services_fonts_body } from "$paraglide/messages/site_legal_services_fonts_body.js";
import { site_legal_services_fonts_term } from "$paraglide/messages/site_legal_services_fonts_term.js";
import { site_legal_services_github_body } from "$paraglide/messages/site_legal_services_github_body.js";
import { site_legal_services_intro } from "$paraglide/messages/site_legal_services_intro.js";
import { site_legal_services_title } from "$paraglide/messages/site_legal_services_title.js";
import { site_legal_software_bundle } from "$paraglide/messages/site_legal_software_bundle.js";
import { site_legal_software_license } from "$paraglide/messages/site_legal_software_license.js";
import { site_legal_software_modify } from "$paraglide/messages/site_legal_software_modify.js";
import { site_legal_software_requirement } from "$paraglide/messages/site_legal_software_requirement.js";
import { site_legal_software_sell } from "$paraglide/messages/site_legal_software_sell.js";
import { site_legal_software_title } from "$paraglide/messages/site_legal_software_title.js";
import { site_legal_software_use } from "$paraglide/messages/site_legal_software_use.js";
import { site_legal_terms_accent } from "$paraglide/messages/site_legal_terms_accent.js";
import { site_legal_terms_close } from "$paraglide/messages/site_legal_terms_close.js";
import { site_legal_terms_contact_body } from "$paraglide/messages/site_legal_terms_contact_body.js";
import { site_legal_terms_lede } from "$paraglide/messages/site_legal_terms_lede.js";
import { site_legal_terms_title } from "$paraglide/messages/site_legal_terms_title.js";
import { site_legal_trademarks_body } from "$paraglide/messages/site_legal_trademarks_body.js";
import { site_legal_trademarks_title } from "$paraglide/messages/site_legal_trademarks_title.js";
import { site_legal_warranty_label } from "$paraglide/messages/site_legal_warranty_label.js";
import { site_legal_warranty_plain } from "$paraglide/messages/site_legal_warranty_plain.js";
import { site_legal_warranty_title } from "$paraglide/messages/site_legal_warranty_title.js";
import { repo } from "#src/site";

const historyUrl = `${repo}/commits/master/web/messages/pages/legal`;
const issuesUrl = `${repo}/issues`;
const licenseUrl = `${repo}/blob/master/LICENSE`;
const googlePrivacyUrl = "https://policies.google.com/privacy";
const optOutUrl = "https://tools.google.com/dlpage/gaoptout";
const authorUrl = "https://hmziq.rs";
const company = "Zed Industries, Inc.";
const warranty =
  'THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE, AND NON-INFRINGEMENT.';

function scope(): LegalDocumentSection {
  return {
    id: "scope",
    title: site_legal_scope_title(),
    blocks: [
      ["p", site_legal_scope_covers()],
      ["p", site_legal_scope_default_build()],
    ],
  };
}

function dataWeCollect(): LegalDocumentSection {
  return {
    id: "data-we-collect",
    title: site_legal_collect_title(),
    blocks: [
      ["p", site_legal_collect_intro()],
      [
        "ul",
        [
          site_legal_collect_page_views(),
          site_legal_collect_device(),
          site_legal_collect_ip(),
          site_legal_collect_session(),
        ],
      ],
      ["p", site_legal_collect_cookies()],
    ],
  };
}

function dataWeDoNotCollect(): LegalDocumentSection {
  return {
    id: "data-we-dont",
    title: site_legal_not_collect_title(),
    blocks: [
      ["ul", [site_legal_not_collect_pii(), site_legal_not_collect_trackers(), site_legal_not_collect_telemetry()]],
    ],
  };
}

function thirdPartyServices(): LegalDocumentSection {
  return {
    id: "third-party",
    title: site_legal_services_title(),
    blocks: [
      ["p", site_legal_services_intro()],
      [
        "defs",
        [
          [site_legal_services_analytics_term(), site_legal_services_analytics_body({ policyUrl: googlePrivacyUrl })],
          [site_legal_services_fonts_term(), site_legal_services_fonts_body()],
          ["GitHub", site_legal_services_github_body({ repoUrl: repo })],
        ],
      ],
    ],
  };
}

function yourRights(): LegalDocumentSection {
  return {
    id: "your-rights",
    title: site_legal_rights_title(),
    blocks: [["p", site_legal_rights_body({ optOutUrl })]],
  };
}

function policyChanges(): LegalDocumentSection {
  return {
    id: "changes",
    title: site_legal_changes_title(),
    blocks: [["p", site_legal_changes_body({ historyUrl })]],
  };
}

function privacyContact(): LegalDocumentSection {
  return {
    id: "contact",
    title: site_legal_contact_title(),
    blocks: [["p", site_legal_privacy_contact_body({ issuesUrl })]],
  };
}

export function privacy(): LegalDocument {
  return {
    title: site_legal_privacy_title(),
    accent: site_legal_privacy_accent(),
    updated: "2026-12-30",
    lede: site_legal_privacy_lede(),
    sections: [
      scope(),
      dataWeCollect(),
      dataWeDoNotCollect(),
      thirdPartyServices(),
      yourRights(),
      policyChanges(),
      privacyContact(),
    ],
    close: { label: site_legal_privacy_close(), href: issuesUrl, external: true },
  };
}

function acceptance(): LegalDocumentSection {
  return {
    id: "acceptance",
    title: site_legal_acceptance_title(),
    blocks: [["p", site_legal_acceptance_body()]],
  };
}

function software(): LegalDocumentSection {
  return {
    id: "software",
    title: site_legal_software_title(),
    blocks: [
      ["p", site_legal_software_license({ licenseUrl })],
      [
        "ul",
        [
          site_legal_software_use(),
          site_legal_software_modify(),
          site_legal_software_bundle(),
          site_legal_software_sell(),
        ],
      ],
      ["p", site_legal_software_requirement()],
    ],
  };
}

function noWarranty(): LegalDocumentSection {
  return {
    id: "no-warranty",
    title: site_legal_warranty_title(),
    blocks: [
      ["caps", site_legal_warranty_label(), warranty],
      ["p", site_legal_warranty_plain()],
    ],
  };
}

function dependencies(): LegalDocumentSection {
  return {
    id: "third-party-deps",
    title: site_legal_deps_title(),
    blocks: [
      ["p", site_legal_deps_intro()],
      [
        "defs",
        [
          ["GPUI", site_legal_deps_gpui(), "https://github.com/zed-industries/gpui"],
          ["GPUI Kit", site_legal_deps_gpui_kit(), "https://github.com/longbridge/gpui-kit"],
          ["rust-i18n", site_legal_deps_rust_i18n(), "https://crates.io/crates/rust-i18n"],
          ["koruma", site_legal_deps_koruma(), "https://github.com/stayhydated/koruma"],
        ],
      ],
    ],
  };
}

function responsibilities(): LegalDocumentSection {
  return {
    id: "responsibilities",
    title: site_legal_duties_title(),
    blocks: [
      ["p", site_legal_duties_intro()],
      [
        "ul",
        [
          site_legal_duties_own(),
          site_legal_duties_legal(),
          site_legal_duties_licenses(),
          site_legal_duties_independent(),
        ],
      ],
    ],
  };
}

function trademarks(): LegalDocumentSection {
  return {
    id: "trademarks",
    title: site_legal_trademarks_title(),
    blocks: [["p", site_legal_trademarks_body({ company })]],
  };
}

function modifications(): LegalDocumentSection {
  return {
    id: "modifications",
    title: site_legal_modifications_title(),
    blocks: [["p", site_legal_modifications_body({ historyUrl })]],
  };
}

function governingLaw(): LegalDocumentSection {
  return {
    id: "governing-law",
    title: site_legal_governing_title(),
    blocks: [["p", site_legal_governing_body()]],
  };
}

function termsContact(): LegalDocumentSection {
  return {
    id: "contact",
    title: site_legal_contact_title(),
    blocks: [["p", site_legal_terms_contact_body({ issuesUrl, authorUrl })]],
  };
}

export function terms(): LegalDocument {
  return {
    title: site_legal_terms_title(),
    accent: site_legal_terms_accent(),
    updated: "2026-12-22",
    lede: site_legal_terms_lede(),
    sections: [
      acceptance(),
      software(),
      noWarranty(),
      dependencies(),
      responsibilities(),
      trademarks(),
      modifications(),
      governingLaw(),
      termsContact(),
    ],
    close: { label: site_legal_terms_close(), href: repo, external: true },
  };
}
