import { AdapterError, Provider } from './types.js'
import type { PaymentAdapter, PaymentRequest, PaymentResult, TxnStatus } from './types.js'

function tambalaTomkw(tambala: bigint): string {
  const mkw = tambala / 100n
  const cents = tambala % 100n
  return `${mkw}.${cents.toString().padStart(2, '0')}`
}

function mapStatus(s: string): TxnStatus {
  switch (s.toUpperCase()) {
    case 'TS': return 'success'
    case 'TF': return 'failed'
    case 'TC': return 'cancelled'
    default:   return 'pending'
  }
}

type TokenResponse = { access_token: string; expires_in: number }
type InitiateResponse = {
  data: { transaction: { id: string; status: string } }
  status: { code: string; message: string; result_code: string; success: boolean }
}
type StatusResponse = {
  data: { transaction: { status: string } }
  status: { success: boolean; message: string; result_code: string }
}

export class AirtelAdapter implements PaymentAdapter {
  private readonly baseUrl: string
  private readonly clientId: string
  private readonly clientSecret: string
  private readonly country: string
  private readonly currency = 'MWK'
  private tokenCache: { token: string; expiresAt: number } | null = null

  constructor() {
    const baseUrl = process.env['AIRTEL_BASE_URL']
    const clientId = process.env['AIRTEL_CLIENT_ID']
    const clientSecret = process.env['AIRTEL_CLIENT_SECRET']
    if (!baseUrl)      throw new Error('AIRTEL_BASE_URL not set')
    if (!clientId)     throw new Error('AIRTEL_CLIENT_ID not set')
    if (!clientSecret) throw new Error('AIRTEL_CLIENT_SECRET not set')
    this.baseUrl      = baseUrl
    this.clientId     = clientId
    this.clientSecret = clientSecret
    this.country      = process.env['AIRTEL_COUNTRY'] ?? 'MW'
  }

  provider(): Provider { return Provider.Airtel }

  private async getToken(): Promise<string> {
    const now = Date.now()
    if (this.tokenCache && this.tokenCache.expiresAt > now + 30_000) {
      return this.tokenCache.token
    }
    const res = await fetch(`${this.baseUrl}/auth/oauth2/token`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        client_id: this.clientId,
        client_secret: this.clientSecret,
        grant_type: 'client_credentials',
      }),
    })
    if (!res.ok) {
      throw new AdapterError('token fetch failed', 'AUTH_FAILED', Provider.Airtel)
    }
    const data = await res.json() as TokenResponse
    this.tokenCache = { token: data.access_token, expiresAt: now + data.expires_in * 1000 }
    return this.tokenCache.token
  }

  async initiate(req: PaymentRequest): Promise<PaymentResult> {
    const token  = await this.getToken()
    const amount = tambalaTomkw(req.amountTambala)
    const res = await fetch(`${this.baseUrl}/merchant/v2/payments/`, {
      method: 'POST',
      headers: {
        'Authorization': `Bearer ${token}`,
        'Content-Type': 'application/json',
        'X-Country':    this.country,
        'X-Currency':   this.currency,
      },
      body: JSON.stringify({
        reference:   req.reference,
        subscriber:  { country: this.country, currency: this.currency, msisdn: req.phoneNumber },
        transaction: { amount, country: this.country, currency: this.currency, id: req.reference },
      }),
    })
    if (!res.ok) {
      const text = await res.text()
      throw new AdapterError(`initiate failed: ${text}`, 'INITIATE_FAILED', Provider.Airtel)
    }
    const data = await res.json() as InitiateResponse
    if (!data.status.success) {
      throw new AdapterError(data.status.message, data.status.result_code, Provider.Airtel)
    }
    return {
      txnId:         data.data.transaction.id,
      status:        mapStatus(data.data.transaction.status),
      provider:      Provider.Airtel,
      amountTambala: req.amountTambala,
    }
  }

  async status(txnId: string): Promise<TxnStatus> {
    const token = await this.getToken()
    const res = await fetch(`${this.baseUrl}/standard/v1/payments/${txnId}`, {
      headers: {
        'Authorization': `Bearer ${token}`,
        'X-Country':    this.country,
        'X-Currency':   this.currency,
      },
    })
    if (!res.ok) {
      throw new AdapterError('status check failed', 'STATUS_FAILED', Provider.Airtel)
    }
    const data = await res.json() as StatusResponse
    if (!data.status.success) {
      throw new AdapterError(data.status.message, data.status.result_code, Provider.Airtel)
    }
    return mapStatus(data.data.transaction.status)
  }
}
