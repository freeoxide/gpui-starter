import { appPages } from "#src/lib/home";

export type AppPage = (typeof appPages)[number]["value"];
export type AppLocale = "en" | "zh";

export const appChrome = {
  en: {
    menus: ["Edit", "Window", "Go", "Tools"],
    theme: "theme:",
    navigation: "Navigation",
    pages: Object.fromEntries(appPages.map(({ value, label }) => [value, label])) as Record<AppPage, string>,
    route: "Route:",
    status: [
      "Tasks: 0",
      "Unread: 0",
      "Connectivity: Online",
      "Session: SignedOut",
      "Notifications: user-notify",
      "Degraded: No",
      "LastError: None",
    ],
  },
  zh: {
    menus: ["编辑", "窗口", "前往", "工具"],
    theme: "主题：",
    navigation: "导航",
    pages: {
      home: "首页",
      form: "表单",
      settings: "设置",
      notifications: "通知",
      diagnostics: "诊断",
      query: "查询演练场",
      error: "错误演练场",
      about: "关于",
      "sign-in": "登录",
    },
    route: "路由:",
    status: ["任务: 0", "未读: 0", "连接: 在线", "会话: 已登出", "通知: user-notify", "降级: 否", "最近错误: 无"],
  },
} satisfies Record<AppLocale, object>;

export const appSettings = {
  en: {
    title: "Settings",
    darkMode: "Dark Mode",
    language: "Language",
    account: "Account",
    signedOut: "Not signed in",
    signIn: "Sign In...",
    accountRows: [
      ["Provider", "email"],
      ["Token store", "OS keyring (gpui-starter.auth)"],
      ["Access token expires", "No expiry advertised"],
    ],
    notifications: "Native Local Notifications",
    notificationRows: [
      ["Backend", "user-notify"],
      ["Permission", "Not requested"],
    ],
  },
  zh: {
    title: "设置",
    darkMode: "深色模式",
    language: "语言",
    account: "账号",
    signedOut: "未登录",
    signIn: "登录...",
    accountRows: [
      ["登录提供方", "email"],
      ["令牌存储", "OS keyring (gpui-starter.auth)"],
      ["访问令牌过期时间", "无过期时间"],
    ],
    notifications: "原生本地通知",
    notificationRows: [["后端", "user-notify"]],
  },
};
