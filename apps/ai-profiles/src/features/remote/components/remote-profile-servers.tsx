import type { RemoteHost, RemoteSession } from '@/lib/types'

import { LoaderCircle } from 'lucide-react'

import { sessionErrorMessage } from '@/features/profiles/components/session-error-message'
import { SessionRowBase, sessionPanelClasses } from '@/features/profiles/components/session-row-base'

import { useRemoteRcServers, useRemoteSessions } from '../api/use-remote'
import { groupByServer } from '../lib/served'
import { sessionTitle } from '../lib/session-labels'
import { OpenInClaudeButton } from './open-in-claude-button'
import { RemoteRcServers } from './remote-rc-servers'

type RemoteServersProps = {
  /** The host the profile is on. */
  host: RemoteHost
  /** The profile whose servers these are. */
  account: string
  /** Whose account it is: Open in Claude goes to the app here signed in as it. */
  email: string | null
  /** The host's home folder, which folders are shortened against. */
  home?: string
}

/**
 * The profile's Remote Control servers, with the sessions each serves under
 * it, or that it has none yet.
 */
export function RemoteServers({ host, account, email, home }: RemoteServersProps) {
  const servers = useRemoteRcServers(host.id, account)
  const sessions = useRemoteSessions(host.id, account)
  const { byServer } = groupByServer(sessions.data ?? [], servers.data)
  if (servers.isError) {
    return (
      <p role="alert" className="mb-6 text-meta text-red">
        {sessionErrorMessage(servers.error, `Could not read ${host.label}'s Remote Control servers.`)}
      </p>
    )
  }
  if (servers.isSuccess && servers.data.length === 0) {
    return (
      <section aria-label="Remote Control servers" className="mb-6">
        <div className={sessionPanelClasses}>
          <p className="px-[13px] py-[10px] text-meta text-muted">
            No Remote Control servers yet. Start one, and the Claude apps on your devices can start sessions in its
            folder.
          </p>
        </div>
      </section>
    )
  }
  return (
    <RemoteRcServers
      host={host}
      account={account}
      home={home}
      sessionsOf={(server) =>
        byServer
          .get(server.pid)
          ?.map((session) => <ServedSessionRow key={session.id} session={session} email={email} home={home} />)
      }
    />
  )
}

type ServedSessionRowProps = {
  /** A session a server serves. */
  session: RemoteSession
  /** Whose account it is: Open in Claude goes to the app here signed in as it. */
  email: string | null
  /** The host's home folder. */
  home?: string
}

/** A session a server serves: its title and time, and Open in Claude once it's connected. */
function ServedSessionRow({ session, email, home }: ServedSessionRowProps) {
  return (
    <SessionRowBase
      title={sessionTitle(session)}
      folder={session.cwd}
      home={home}
      at={session.updatedAt}
      actions={<RemoteControlStatus session={session} email={email} />}
    />
  )
}

/**
 * Open in Claude once Remote Control is connected, and a spinner where it
 * will be while it connects.
 */
function RemoteControlStatus({ session, email }: Omit<ServedSessionRowProps, 'home'>) {
  if (session.remoteControl && session.bridgeSessionId) {
    return <OpenInClaudeButton email={email} bridgeSessionId={session.bridgeSessionId} />
  }
  if (!session.remoteControlConnecting) {
    return null
  }
  return (
    <span
      role="status"
      aria-label="Remote Control is connecting"
      title="Remote Control is connecting. Open in Claude shows once it has."
      className="inline-flex h-7 shrink-0 items-center justify-center rounded-md border border-blue/45 bg-blue/[0.12] px-2.5 text-blue"
    >
      <LoaderCircle aria-hidden className="h-3.5 w-3.5 animate-spin" />
    </span>
  )
}
