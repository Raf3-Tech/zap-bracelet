import { AdapterError, Provider } from './types.js'
import type { SessionRequest, SessionResult, WifiAdapter } from './types.js'

type SessionResponse = { token: string; expires_at: string }

export class AfrimaxAdapter implements WifiAdapter {
  private readonly baseUrl: string
  private readonly apiKey: string

  constructor() {
    const baseUrl = process.env['AFRIMAX_BASE_URL']
    const apiKey  = process.env['AFRIMAX_API_KEY']
    if (!baseUrl) throw new Error('AFRIMAX_BASE_URL not set')
    if (!apiKey)  throw new Error('AFRIMAX_API_KEY not set')
    this.baseUrl = baseUrl
    this.apiKey  = apiKey
  }

  async startSession(req: SessionRequest): Promise<SessionResult> {
    const res = await fetch(`${this.baseUrl}/v1/sessions`, {
      method: 'POST',
      headers: {
        'Authorization': `Bearer ${this.apiKey}`,
        'Content-Type':  'application/json',
      },
      body: JSON.stringify({
        device_mac:       req.deviceMac,
        duration_minutes: req.durationMinutes,
      }),
    })
    if (!res.ok) {
      const text = await res.text()
      throw new AdapterError(`session start failed: ${text}`, 'SESSION_FAILED', Provider.Afrimax)
    }
    const data = await res.json() as SessionResponse
    return { token: data.token, expiresAt: data.expires_at }
  }
}
