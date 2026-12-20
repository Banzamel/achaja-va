// The only place that imports @tauri-apps/*: everything else uses these adapters.
export { commands, errorMessage } from './commands.ts';
export type {
  Account,
  AgentRow,
  AppInfo,
  Devices,
  JiraIssue,
  NewsOverview,
  NewsRecent,
  PhoneOverview,
  CalendarEvent,
  Project,
  Session,
  Speaker,
  StatDay,
  StatRow,
  StatTop,
  StatTotals,
  TokenStats,
  Tokens,
  TrayTexts,
  UsageWindow,
} from './commands.ts';
export type { AgentConversation, BridgeStatus, WaitingIssue } from './workTypes.ts';
export {
  copyToClipboard,
  currentWindow,
  insideTauri,
  isFullscreen,
  onEvent,
  onWindowPlace,
  pickFolder,
  pickImage,
  setFullscreen,
  setPageZoom,
  windowGeometry,
} from './window.ts';
export { windowFrame } from './windowFrame.ts';
