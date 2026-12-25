/**
 * Typed query-key factory.
 *
 * Hierarchical: `keys.profiles.detail(id)` is a child of `keys.profiles.all`,
 * so a single invalidation of `keys.profiles.all` invalidates every detail
 * subtree. Adding new feature keys is a matter of nesting another object.
 */
export const queryKeys = {
  profiles: {
    all: ['profiles'] as const,
    detail: (id: string) => ['profiles', id] as const,
    paths: (id: string) => ['profiles', id, 'paths'] as const,
    account: (id: string) => ['profiles', id, 'account'] as const,
  },
  // Remote hosts and what they report, outside `profiles` so a local
  // reorder doesn't refetch a machine across the network.
  mcpCommand: ['mcp-command'] as const,
  sharing: ['sharing'] as const,
  remote: {
    all: ['remote'] as const,
    hosts: ['remote', 'hosts'] as const,
    info: (hostId: string) => ['remote', hostId, 'info'] as const,
    accounts: (hostId: string) => ['remote', hostId, 'accounts'] as const,
    sessions: (hostId: string, account: string) => ['remote', hostId, 'accounts', account, 'sessions'] as const,
    rcServers: (hostId: string, account: string) => ['remote', hostId, 'accounts', account, 'rc-servers'] as const,
    dirs: (hostId: string, path: string | null) => ['remote', hostId, 'dirs', path] as const,
    window: (hostId: string, account: string, windowId: string) =>
      ['remote', hostId, 'accounts', account, 'windows', windowId] as const,
  },
  dependencies: ['dependencies'] as const,
  migration: {
    existing: ['migration', 'existing'] as const,
    sizes: ['migration', 'sizes'] as const,
    backups: ['migration', 'backups'] as const,
  },
  appState: ['app-state'] as const,
  shell: ['shell'] as const,
} as const
