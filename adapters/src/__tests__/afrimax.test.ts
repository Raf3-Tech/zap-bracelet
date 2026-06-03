import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { AfrimaxAdapter } from '../afrimax.js'
import { AdapterError, Provider } from '../types.js'

function mockFetch(body: object, ok = true) {
  return vi.fn().mockResolvedValue({
    ok,
    json: () => Promise.resolve(body),
    text: () => Promise.resolve(ok ? '' : 'error'),
  })
}

beforeEach(() => {
  process.env['AFRIMAX_BASE_URL'] = 'https://afrimax.example'
  process.env['AFRIMAX_API_KEY']  = 'af-key'
})

afterEach(() => {
  vi.restoreAllMocks()
  delete process.env['AFRIMAX_BASE_URL']
  delete process.env['AFRIMAX_API_KEY']
})

describe('AfrimaxAdapter', () => {
  describe('startSession()', () => {
    it('returns token and expiresAt on success', async () => {
      vi.stubGlobal('fetch', mockFetch({ token: 'sess-tok', expires_at: '2026-06-01T00:00:00Z' }))
      const result = await new AfrimaxAdapter().startSession({
        deviceMac:       'AA:BB:CC:DD:EE:FF',
        durationMinutes: 60,
      })
      expect(result.token).toBe('sess-tok')
      expect(result.expiresAt).toBe('2026-06-01T00:00:00Z')
    })

    it('sends device_mac and duration_minutes in body', async () => {
      const fetchMock = mockFetch({ token: 't', expires_at: 'e' })
      vi.stubGlobal('fetch', fetchMock)
      await new AfrimaxAdapter().startSession({ deviceMac: 'DE:AD:BE:EF:00:01', durationMinutes: 30 })
      const body = JSON.parse(fetchMock.mock.calls[0]![1]!.body as string)
      expect(body.device_mac).toBe('DE:AD:BE:EF:00:01')
      expect(body.duration_minutes).toBe(30)
    })

    it('sends Authorization Bearer header', async () => {
      const fetchMock = mockFetch({ token: 't', expires_at: 'e' })
      vi.stubGlobal('fetch', fetchMock)
      await new AfrimaxAdapter().startSession({ deviceMac: 'AA:BB', durationMinutes: 5 })
      expect(fetchMock.mock.calls[0]![1]!.headers['Authorization']).toBe('Bearer af-key')
    })

    it('throws AdapterError on HTTP failure', async () => {
      vi.stubGlobal('fetch', mockFetch({}, false))
      await expect(new AfrimaxAdapter().startSession({ deviceMac: 'x', durationMinutes: 1 }))
        .rejects.toBeInstanceOf(AdapterError)
    })

    it('throws AdapterError with Afrimax provider tag', async () => {
      vi.stubGlobal('fetch', mockFetch({}, false))
      await expect(new AfrimaxAdapter().startSession({ deviceMac: 'x', durationMinutes: 1 }))
        .rejects.toMatchObject({ code: 'SESSION_FAILED', provider: Provider.Afrimax })
    })
  })
})
