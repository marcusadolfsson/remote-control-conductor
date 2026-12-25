import type { RemoteSession } from '@/lib/types'

import { describe, expect, it } from 'vitest'

import { sessionTitle, updateVersions } from './session-labels'

function session(overrides: Partial<RemoteSession> = {}): RemoteSession {
  return {
    id: 'abc',
    cwd: '/home/marcus/app',
    title: null,
    named: false,
    lastPrompt: null,
    updatedAt: '2026-09-01T12:00:00Z',
    sizeBytes: 0,
    running: true,
    window: null,
    remoteControl: false,
    bridgeSessionId: null,
    ...overrides,
  }
}

describe('sessionTitle', () => {
  it('calls a session by its title, else its last prompt, else its id', () => {
    expect(sessionTitle(session({ title: 'Fix login', lastPrompt: 'hi' }))).toBe('Fix login')
    expect(sessionTitle(session({ lastPrompt: 'hi' }))).toBe('hi')
    expect(sessionTitle(session())).toBe('abc')
  })
})

describe('update versions', () => {
  it('reads as from → to while a session waits on an update and both are known', () => {
    const waiting = session({ updatePending: true, claudeVersion: '2.1.281', installedVersion: '2.1.282' })
    expect(updateVersions(waiting)).toBe('2.1.281 → 2.1.282')
    expect(updateVersions({ ...waiting, installedVersion: null })).toBeNull()
    expect(updateVersions({ ...waiting, updatePending: false })).toBeNull()
  })
})
