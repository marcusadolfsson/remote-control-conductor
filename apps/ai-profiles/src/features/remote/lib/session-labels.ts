import type { RemoteSession } from '@/lib/types'

/** What a session is called: its title, else its last prompt, else its id. */
export function sessionTitle(session: Pick<RemoteSession, 'id' | 'title' | 'lastPrompt'>): string {
  return session.title ?? session.lastPrompt ?? session.id
}

/**
 * Pure: the update a restart brings a session, as `2.1.281 → 2.1.282`, when
 * it waits on one and both versions are known.
 */
export function updateVersions(
  session: Pick<RemoteSession, 'updatePending' | 'claudeVersion' | 'installedVersion'>,
): string | null {
  if (!session.updatePending || !session.claudeVersion || !session.installedVersion) {
    return null
  }
  return `${session.claudeVersion} → ${session.installedVersion}`
}
