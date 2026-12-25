import type { AppId } from './app-registry'

export type { AppId } from './app-registry'

export type Surfaces = {
  gui: boolean
  cli: boolean
}

export type Profile = {
  id: string
  app: AppId
  name: string
  slug: string
  color: string
  createdAt: string
  surfaces: Surfaces
  /**
   * Whether the desktop launcher is a wrapper app with a Dock identity of its
   * own (icon, label, pinnable tile) rather than a script that opens the stock
   * app. Off for profiles saved before the setting existed.
   */
  distinctDockIcon: boolean
  /**
   * RFC 3339 timestamp of the last `launched_gui` or `copied_cli` event,
   * or `null` if this profile has never been used.
   */
  lastUsedAt: string | null
}

export type DefaultEntry = {
  id: string
  app: AppId
  /** The custom name when the user gave one, else the app's display name. */
  name: string
  /** The name the user gave this entry, or `null` for the stock label. */
  customName: string | null
  surfaces: Surfaces
}

export type SidebarEntry = { kind: 'managed'; profile: Profile } | { kind: 'default'; entry: DefaultEntry }

export type AppError = {
  kind: 'Io' | 'Json' | 'Validation' | 'NotFound' | 'NotInstalled' | 'Remote'
  message: string
  /**
   * For `Remote`: the server's code (`unauthorized`, `not_found`, …) or the
   * client's own (`offline`, `cert_mismatch`).
   */
  code?: string
}

export type Surface = 'gui' | 'cli'

export type ProfilePatch = {
  name?: string
  color?: string
  /**
   * Switching this rebuilds the launcher in the other shape.
   */
  distinctDockIcon?: boolean
}

/**
 * Why a profile's own Dock-icon launcher was skipped for one launch.
 */
export type WrapperBypass = {
  /**
   * A sentence on what went wrong with the launcher.
   */
  reason: string
}

/**
 * What opening a profile's desktop app came to.
 */
export type LaunchResult = {
  /**
   * The profile, with its last-used time stamped.
   */
  profile: Profile
  /**
   * Set when the profile asks for a launcher of its own that was left out of
   * this launch, with why. The setting itself is untouched.
   */
  wrapperBypass: WrapperBypass | null
}

export type ProfilePaths = {
  dataDir: string
  guiDataDir: string
  cliConfigDir: string
  guiLauncherPath: string | null
  cliWrapperPath: string | null
}

export type ExistingInstallInfo = {
  guiPath: string | null
  cliPath: string | null
  /**
   * Bytes on disk for each detected install. `null` when the corresponding
   * path is also `null` (nothing detected) OR when the size walk hasn't
   * run yet — the boot-time `detect_existing_install` IPC returns `null`
   * here to keep startup fast; sizes arrive later via `detect_existing_sizes`.
   * Permission-denied subpaths during the walk are silently skipped on the
   * Rust side, so the eventual value is best-effort.
   */
  guiSizeBytes: number | null
  cliSizeBytes: number | null
}

export type ExistingInstallSizes = {
  guiSizeBytes: number | null
  cliSizeBytes: number | null
}

export type ImportExistingInput = {
  name: string
  color: string
  includeGui: boolean
  includeCli: boolean
}

export type MigrationBackupInfo = {
  path: string
  createdAtMs: number
  sizeBytes: number
  eligibleForCleanup: boolean
}

export type AppDependency = {
  guiInstalled: boolean
  cliInstalled: boolean
}

export type Dependencies = {
  apps: Record<AppId, AppDependency>
  localBinOnPath: boolean
}

export type Shell = 'zsh' | 'bash' | 'fish'

export type PathHookOutcome =
  | { outcome: 'alreadyInstalled'; rcPath: string }
  | { outcome: 'installed'; rcPath: string; backupPath: string }

export type ThemeMode = 'light' | 'system' | 'dark'

export type AppState = {
  welcomeShown: boolean
  migrationDismissedAt: string | null
  pathBannerDismissedAt: string | null
  themeMode: ThemeMode
  selectedEntryId: string | null
  /**
   * When the user first confirmed they understand what giving a profile its own
   * Dock icon involves. `null` until then, which is when the explanation is shown.
   */
  dockIconAcknowledgedAt: string | null
  /** Names the user gave the stock-install entries. Absent key → stock label. */
  defaultProfileNames: Partial<Record<AppId, string>>
}

export type AppStatePatch = {
  welcomeShown?: boolean
  migrationDismissedAt?: string
  pathBannerDismissedAt?: string
  themeMode?: ThemeMode
  clearMigrationDismissed?: boolean
  clearPathBannerDismissed?: boolean
  selectedEntryId?: string | null
  clearSelectedEntryId?: boolean
  /**
   * Records the acknowledgement. It cannot be taken back.
   */
  dockIconAcknowledgedAt?: string
  /**
   * Renames one app's stock-install entry. An empty name restores the stock label.
   */
  defaultProfileName?: { app: AppId; name: string }
}

/**
 * What the About dialog renders. Sourced from `Cargo.toml` via Cargo's
 * `env!` macros on the Rust side, so editing the manifest (e.g. setting
 * `repository = "https://github.com/…"`) automatically populates the
 * dialog on next build.
 */
export type AppMetadata = {
  name: string
  version: string
  description: string
  authors: Array<string>
  repository: string | null
  homepage: string | null
  license: string | null
}

/** The account a profile is signed in under, from what its CLI keeps on disk. */
export type ProfileAccount = {
  email: string | null
  /** The person's name, as the app recorded it. */
  name: string | null
  organization: string | null
  /** The subscription, e.g. "Max" or "Pro". */
  plan: string | null
}

/**
 * Whether a profile is signed in, and as whom. `unknown` is signed in, or may
 * be, as an account nothing on disk names: a Claude desktop app signed in as
 * someone its `.claude.json` doesn't mention.
 */
export type AccountStatus =
  | { status: 'signedIn'; account: ProfileAccount }
  | { status: 'signedOut' }
  | { status: 'unknown' }

/** A Linux machine running remote-control-conductor-server that this Mac is paired with. */
export type RemoteHost = {
  id: string
  /** What the sidebar calls it. */
  label: string
  hostname: string
  addresses: Array<string>
  /** SHA-256 of its certificate, lowercase hex. */
  fingerprint: string
  clientId: string
  pairedAt: string
  lastGoodAddress: string | null
  /** How each of its accounts looks as a profile here, by account name. */
  profiles: Record<string, RemoteProfileLook>
}

/** How a remote profile looks in the sidebar. The account itself is the host's. */
export type RemoteProfileLook = {
  color: string
}

/** What a pairing code says, shown before pairing. */
export type PairingPreview = {
  addresses: Array<string>
  /** `AB:CD:…` */
  fingerprint: string
}

export type HostInfo = {
  hostname: string
  home: string
  serverVersion: string
  apiVersion: number
  tmux: { version: string; session: string } | null
  claude: { path: string; version: string | null } | null
  accountsBase: string
  includesDefault: boolean
  /**
   * What the server was set to do, from any Mac paired with it. `null` from a
   * server too old to have settings.
   */
  settings: HostSettings | null
}

/** A server's own settings, changed from the app. */
export type HostSettings = {
  /**
   * Put after every Remote Control name the server gives a session, in
   * parentheses: "Deploy (xjopa1)". `null` leaves names as they are.
   */
  remoteControlSuffix: string | null
}

/** A Claude account on a remote host: one CLAUDE_CONFIG_DIR. */
export type RemoteAccount = {
  name: string
  isDefault: boolean
  configDir: string
  account: ProfileAccount | null
  signedIn: boolean
  /** When the sign-in runs out (RFC 3339), if Claude recorded it. */
  signedInUntil: string | null
  sessions: number
  runningSessions: number
  /** Sessions a sign-out stopped, resuming at the next sign-in: a switch of account. */
  pendingResume?: number
  /** A profile another app owns (a shared Mac's): it can't be renamed or deleted from here. */
  linked?: boolean
}

export type TmuxWindow = {
  session: string
  /** `@7` */
  windowId: string
  paneId: string
}

export type RemoteSession = {
  id: string
  cwd: string | null
  title: string | null
  /** Someone chose the name (Remote Control uses it). */
  named: boolean
  lastPrompt: string | null
  /** RFC 3339. */
  updatedAt: string
  sizeBytes: number
  running: boolean
  window: TmuxWindow | null
  /** Remote Control is connected. */
  remoteControl: boolean
  /** Its id on claude.ai while Remote Control is connected (`session_…`). */
  bridgeSessionId: string | null
  /**
   * Started, but Claude hasn't registered it yet: its window is asking
   * something first, such as whether to trust the folder.
   */
  waiting?: boolean
  /** Started moments ago with Remote Control, which hasn't connected yet. */
  remoteControlConnecting?: boolean
  /** Nothing has been said in it yet: once stopped, it leaves the list. */
  empty?: boolean
  /** The Claude Code version it runs, while it runs. */
  claudeVersion?: string | null
  /**
   * A newer Claude Code is installed than the one it runs ("Update installed ·
   * Restart to update"): a restart takes it on.
   */
  updatePending?: boolean
  /** The newer Claude Code installed on the host, when `updatePending`. */
  installedVersion?: string | null
  /** Started and served by a Remote Control server: it comes back with the server, not on its own. */
  served?: boolean
}

/** The subfolders of a folder on a remote host, for picking where to work. */
export type DirListing = {
  path: string
  /** The folder above, while it's still inside what the host allows. */
  parent: string | null
  home: string
  entries: Array<{ name: string; path: string }>
  truncated: boolean
}

/** Something a started window is waiting on. */
export type Attention = {
  /** `trustPrompt`, or `waiting` for anything else. */
  kind: string
  text: string
}

/**
 * A Remote Control server on a host: `claude remote-control` in a folder, so
 * the Claude apps can start new sessions there.
 */
export type RcServer = {
  pid: number
  /** The folder its sessions start in. */
  folder: string
  /** What the Claude apps call it. */
  name: string | null
  /** `same-dir` (sessions in the folder) or `worktree` (each in a git worktree of its own). */
  spawn: string
  /** The sessions it serves now. */
  sessions: number
  /** Its tmux window, when the host's server started it: only those can be stopped from here. */
  window: TmuxWindow | null
  /** Its page on claude.ai, once connected. */
  environmentUrl: string | null
  /** It's waiting for someone in its window before it connects. */
  attention: Attention | null
  /** The Claude Code it runs, when its host can tell. */
  claudeVersion?: string | null
  /** A newer Claude Code is installed: restarting the server runs it. */
  updatePending?: boolean
  /** That newer version, while an update is pending. */
  installedVersion?: string | null
}

export type StartRcServer = {
  folder: string
  name?: string
  spawn: 'same-dir' | 'worktree'
  trustFolder: boolean
}

export type StartRcServerResult = {
  server: RcServer
  /** One was running in the folder already: nothing was started. */
  alreadyRunning: boolean
  attachCommand: string | null
}

/** Where a deleted remote account's folder went (its host's `.trash`). */
export type DeletedAccount = {
  trashedTo: string
}

/** A sign-in under way on a remote host. */
export type LoginStart = {
  loginId: string
  /** The sign-in page, already opened in the browser. */
  url: string
  /** RFC 3339. */
  expiresAt: string
}

/** What a tmux window the host opened shows now. */
export type WindowScreen = {
  /** The visible screen, one line per row. */
  text: string
  width: number
  height: number
  /** Set once Claude in the window has registered its session. */
  sessionId: string | null
  /** Remote Control is connected. */
  remoteControl: boolean
}

/** One thing to type into a window: a tmux key name (`Enter`, `Down`, `C-c`, …) or plain text. */
export type WindowKey = { key: string } | { text: string }

/** How Claude Desktop and Claude Code start the app's MCP server. */
export type McpCommand = {
  path: string
  /** `claude mcp add …` */
  claudeCode: string
  /** The `mcpServers` entry for `claude_desktop_config.json`. */
  desktopJson: string
}

export type McpInstallStep = { status: 'added' } | { status: 'alreadyThere' } | { status: 'failed'; reason: string }

/** Whether other Macs can pair with this one for its Remote Control servers. */
export type SharingStatus = {
  enabled: boolean
  /** Answering on `port` now. */
  listening: boolean
  /** Why it couldn't start listening, while enabled. */
  error: string | null
  port: number
  clients: Array<{ id: string; name: string; pairedAt: string }>
}

/** A pairing code for another Mac to add this one as a host. */
export type SharingCode = {
  code: string
  /** `host:port`, as the other Mac tries them. */
  hosts: Array<string>
  /** `AB:CD:…` */
  fingerprint: string
}

/** How adding the MCP server to one Claude profile went. */
export type McpInstalled = {
  profile: string
  /** `null` when the profile has no desktop app. */
  desktop: McpInstallStep | null
  /** `null` when the profile has no Claude Code. */
  cli: McpInstallStep | null
}
