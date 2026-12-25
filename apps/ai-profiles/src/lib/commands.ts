import type { AppId } from './app-registry'
import type {
  AccountStatus,
  AppMetadata,
  AppState,
  AppStatePatch,
  DeletedAccount,
  Dependencies,
  DirListing,
  ExistingInstallInfo,
  ExistingInstallSizes,
  HostInfo,
  ImportExistingInput,
  LaunchResult,
  LoginStart,
  McpCommand,
  McpInstalled,
  MigrationBackupInfo,
  PairingPreview,
  PathHookOutcome,
  Profile,
  ProfilePatch,
  ProfilePaths,
  RcServer,
  RemoteAccount,
  RemoteHost,
  RemoteSession,
  SharingCode,
  SharingStatus,
  Shell,
  StartRcServer,
  StartRcServerResult,
  Surface,
  Surfaces,
  WindowKey,
  WindowScreen,
} from './types'

import { invoke } from '@tauri-apps/api/core'
import { writeText } from '@tauri-apps/plugin-clipboard-manager'

import { isLocalHost } from './local-host'

export function listProfiles(): Promise<Array<Profile>> {
  return invoke<Array<Profile>>('list_profiles')
}

export function createProfile(input: {
  app: AppId
  name: string
  color: string
  surfaces: Surfaces
  /**
   * Opt-in: leaving it out gives the profile the plain script launcher.
   */
  distinctDockIcon?: boolean
}): Promise<Profile> {
  return invoke<Profile>('create_profile', input)
}

export function updateProfile(input: { id: string; patch: ProfilePatch }): Promise<Profile> {
  return invoke<Profile>('update_profile', input)
}

export function deleteProfile(input: { id: string; moveToTrash: boolean }): Promise<void> {
  return invoke('delete_profile', input)
}

export function reorderProfiles(ids: Array<string>): Promise<Array<Profile>> {
  return invoke<Array<Profile>>('reorder_profiles', { ids })
}

export function toggleSurface(input: { id: string; surface: Surface; enabled: boolean }): Promise<Profile> {
  return invoke<Profile>('toggle_surface', input)
}

export function openProfileInApp(id: string): Promise<LaunchResult> {
  return invoke<LaunchResult>('open_profile_in_app', { id })
}

export function touchProfileLastUsed(id: string): Promise<Profile> {
  return invoke<Profile>('touch_profile_last_used', { id })
}

export function openInFinder(path: string): Promise<void> {
  return invoke('open_in_finder', { path })
}

export function openDefaultGui(app: AppId, dataDir: string): Promise<void> {
  return invoke('open_default_gui', { app, dataDir })
}

export function profilePaths(id: string): Promise<ProfilePaths> {
  return invoke<ProfilePaths>('profile_paths', { id })
}

export function profileAccount(id: string): Promise<AccountStatus> {
  return invoke<AccountStatus>('profile_account', { id })
}

export function copyToClipboard(text: string): Promise<void> {
  return writeText(text)
}

export function detectExistingInstall(app: AppId): Promise<ExistingInstallInfo> {
  return invoke<ExistingInstallInfo>('detect_existing_install', { app })
}

export function detectExistingSizes(app: AppId): Promise<ExistingInstallSizes> {
  return invoke<ExistingInstallSizes>('detect_existing_sizes', { app })
}

export function importExistingInstall(app: AppId, input: ImportExistingInput): Promise<Profile> {
  return invoke<Profile>('import_existing_install', { app, input })
}

export function listMigrationBackups(): Promise<Array<MigrationBackupInfo>> {
  return invoke<Array<MigrationBackupInfo>>('list_migration_backups')
}

export function deleteMigrationBackup(path: string): Promise<void> {
  return invoke('delete_migration_backup', { path })
}

export function checkDependencies(): Promise<Dependencies> {
  return invoke<Dependencies>('check_dependencies')
}

export function detectShell(): Promise<Shell> {
  return invoke<Shell>('detect_shell')
}

export function installPathHook(shell: Shell): Promise<PathHookOutcome> {
  return invoke<PathHookOutcome>('install_path_hook', { shell })
}

export function loadAppState(): Promise<AppState> {
  return invoke<AppState>('load_app_state')
}

export function updateAppState(patch: AppStatePatch): Promise<AppState> {
  return invoke<AppState>('update_app_state', { patch })
}

export function getAppMetadata(): Promise<AppMetadata> {
  return invoke<AppMetadata>('get_app_metadata')
}

export function openExternalUrl(url: string): Promise<void> {
  return invoke('open_external_url', { url })
}

export function openCliLogin(id: string): Promise<void> {
  return invoke('open_cli_login', { id })
}

export function remoteListHosts(): Promise<Array<RemoteHost>> {
  return invoke<Array<RemoteHost>>('remote_list_hosts')
}

export function remotePreviewPairing(code: string): Promise<PairingPreview> {
  return invoke<PairingPreview>('remote_preview_pairing', { code })
}

export function remotePairHost(input: { code: string; label?: string }): Promise<RemoteHost> {
  return invoke<RemoteHost>('remote_pair_host', { code: input.code, label: input.label ?? null })
}

export function remoteRenameHost(input: { hostId: string; label: string }): Promise<RemoteHost> {
  return invoke<RemoteHost>('remote_rename_host', input)
}

export function remoteRemoveHost(hostId: string): Promise<void> {
  return invoke('remote_remove_host', { hostId })
}

export function remoteHostInfo(hostId: string): Promise<HostInfo> {
  return invoke<HostInfo>('remote_host_info', { hostId })
}

export function remoteListAccounts(hostId: string): Promise<Array<RemoteAccount>> {
  return invoke<Array<RemoteAccount>>('remote_list_accounts', { hostId })
}

export function remoteListSessions(input: { hostId: string; account: string }): Promise<Array<RemoteSession>> {
  return invoke<Array<RemoteSession>>('remote_list_sessions', input)
}

export function remoteListDirs(input: { hostId: string; path?: string }): Promise<DirListing> {
  if (isLocalHost(input.hostId)) {
    return invoke<DirListing>('local_list_dirs', { path: input.path ?? null })
  }
  return invoke<DirListing>('remote_list_dirs', { hostId: input.hostId, path: input.path ?? null })
}

/** A profile's Remote Control servers on a host. */
export function remoteListRcServers(input: { hostId: string; account: string }): Promise<Array<RcServer>> {
  if (isLocalHost(input.hostId)) {
    return invoke<Array<RcServer>>('local_list_rc_servers', { profileId: input.account })
  }
  return invoke<Array<RcServer>>('remote_list_rc_servers', input)
}

/** Starts a Remote Control server in a folder, or finds the one running there. */
export function remoteStartRcServer(input: {
  hostId: string
  account: string
  request: StartRcServer
}): Promise<StartRcServerResult> {
  if (isLocalHost(input.hostId)) {
    return invoke<StartRcServerResult>('local_start_rc_server', { profileId: input.account, request: input.request })
  }
  return invoke<StartRcServerResult>('remote_start_rc_server', input)
}

/** Stops a Remote Control server the host started. Resolves to whether it was running. */
export function remoteStopRcServer(input: { hostId: string; account: string; pid: number }): Promise<boolean> {
  if (isLocalHost(input.hostId)) {
    return invoke<boolean>('local_stop_rc_server', { profileId: input.account, pid: input.pid })
  }
  return invoke<boolean>('remote_stop_rc_server', input)
}

export function remoteCreateAccount(input: { hostId: string; name: string }): Promise<RemoteAccount> {
  return invoke<RemoteAccount>('remote_create_account', input)
}

/** Where a remote session opened: the Claude app it went to, or claude.ai and why. */
export type OpenedInClaude = {
  app: string | null
  web: string | null
  note: string | null
}

/**
 * Open a remote session's Remote Control view in the Claude app on this Mac
 * signed in as `email`, starting it if needed; on claude.ai otherwise.
 */
export function remoteOpenInClaude(input: {
  email: string | null
  bridgeSessionId: string
  /** The desktop profile asked from: used when it's signed in as `email` too. */
  profileId?: string
}): Promise<OpenedInClaude> {
  return invoke<OpenedInClaude>('remote_open_in_claude', input)
}

/** Rename a remote profile: its account (folder) on the host. */
export function remoteRenameAccount(input: {
  hostId: string
  account: string
  newName: string
  stopRunning: boolean
}): Promise<RemoteAccount> {
  return invoke<RemoteAccount>('remote_rename_account', input)
}

/** Give a remote profile its color. Resolves to the host, with it saved. */
export function remoteSetProfileColor(input: { hostId: string; account: string; color: string }): Promise<RemoteHost> {
  return invoke<RemoteHost>('remote_set_profile_color', input)
}

/** Sign a remote profile out. Resolves to how many running sessions were stopped. */
export function remoteLogout(input: {
  hostId: string
  account: string
  stopRunning: boolean
  /** Resume the stopped sessions at the next sign-in: switching account. */
  resumeAfterSignIn?: boolean
}): Promise<number> {
  return invoke<number>('remote_logout', input)
}

export function remoteDeleteAccount(input: { hostId: string; account: string }): Promise<DeletedAccount> {
  return invoke<DeletedAccount>('remote_delete_account', input)
}

/** Starts a sign-in on the host and opens its page in the browser. */
export function remoteLoginStart(input: { hostId: string; account: string }): Promise<LoginStart> {
  return invoke<LoginStart>('remote_login_start', input)
}

export function remoteLoginSubmit(input: { hostId: string; loginId: string; code: string }): Promise<RemoteAccount> {
  return invoke<RemoteAccount>('remote_login_submit', input)
}

export function remoteLoginCancel(input: { hostId: string; loginId: string }): Promise<void> {
  return invoke('remote_login_cancel', input)
}

export function remoteWindowScreen(input: {
  hostId: string
  account: string
  windowId: string
}): Promise<WindowScreen> {
  if (isLocalHost(input.hostId)) {
    return invoke<WindowScreen>('local_window_screen', { windowId: input.windowId })
  }
  return invoke<WindowScreen>('remote_window_screen', input)
}

/** Types into a window the host opened; resolves to what it shows after. */
export function remoteWindowKeys(input: {
  hostId: string
  account: string
  windowId: string
  keys: Array<WindowKey>
}): Promise<WindowScreen> {
  if (isLocalHost(input.hostId)) {
    return invoke<WindowScreen>('local_window_keys', { windowId: input.windowId, keys: input.keys })
  }
  return invoke<WindowScreen>('remote_window_keys', input)
}

/**
 * Opens a Terminal window attached over ssh to a remote tmux window. The
 * attach command is checked in Rust; nothing else from the host is run.
 */
/**
 * Opens Terminal attached to the window over ssh, after checking ssh gets in.
 * Resolves to a hint when Terminal is going to ask something (a password, a
 * new host key); rejects, saying what to set up, when ssh can't get in.
 */
/** Opens a Terminal window attached to one of this Mac's server windows. */
export async function localOpenInTerminal(windowId: string): Promise<null> {
  await invoke<void>('local_open_in_terminal', { windowId })
  return null
}

export function remoteOpenInTerminal(input: { hostId: string; attachCommand: string }): Promise<string | null> {
  return invoke<string | null>('remote_open_in_terminal', input)
}

export function sharingStatus(): Promise<SharingStatus> {
  return invoke<SharingStatus>('sharing_status')
}

/** Share this Mac's Remote Control servers with paired Macs, or stop. */
export function sharingSetEnabled(enabled: boolean): Promise<SharingStatus> {
  return invoke<SharingStatus>('sharing_set_enabled', { enabled })
}

export function sharingNewCode(): Promise<SharingCode> {
  return invoke<SharingCode>('sharing_new_code')
}

/** Unpairs a Mac that added this one. */
export function sharingForget(id: string): Promise<SharingStatus> {
  return invoke<SharingStatus>('sharing_forget', { id })
}

export function mcpServerCommand(): Promise<McpCommand> {
  return invoke<McpCommand>('mcp_server_command')
}

export function mcpInstall(): Promise<Array<McpInstalled>> {
  return invoke<Array<McpInstalled>>('mcp_install')
}
