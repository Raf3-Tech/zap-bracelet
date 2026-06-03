import { AdapterError, Provider } from './types.js'
import type { PaymentAdapter, PaymentRequest, PaymentResult, TxnStatus } from './types.js'

function tambalaTomkw(tambala: bigint): string {
  const mkw   = tambala / 100n
  const cents = tambala % 100n
  return `${mkw}.${cents.toString().padStart(2, '0')}`
}

function mapStatus(s: string): TxnStatus {
  switch (s.toLowerCase()) {
    case 'completed': case 'successful': case 'success': return 'success'
    case 'failed':    case 'error':                      return 'failed'
    case 'cancelled': case 'reversed':                   return 'cancelled'
    default:                                             return 'pending'
  }
}

type InitiateResponse = { id: string; status: string }
type StatusResponse   = { status: string }

export class MpambaAdapter implements PaymentAdapter {
  private readonly baseUrl: string
  private readonly apiKey: string

  constructor() {
    const baseUrl = process.env['MPAMBA_BASE_URL']
    const apiKey  = process.env['MPAMBA_API_KEY']
    if (!baseUrl) throw new Error('MPAMBA_BASE_URL not set')
    if (!apiKey)  throw new Error('MPAMBA_API_KEY not set')
    this.baseUrl = baseUrl
    this.apiKey  = apiKey
  }

  provider(): Provider { return Provider.Mpamba }

  async initiate(req: PaymentRequest): Promise<PaymentResult> {
    const res = await fetch(`${this.baseUrl}/v1/transactions`, {
      method: 'POST',
      headers: {
        'Authorization': `ApiKey ${this.apiKey}`,
        'Content-Type':  'application/json',
      },
      body: JSON.stringify({
        amount:    tambalaTomkw(req.amountTambala),
        currency:  'MWK',
        msisdn:    req.phoneNumber,
        reference: req.reference,
      }),
    })
    if (!res.ok) {
      const text = await res.text()
      throw new AdapterError(`initiate failed: ${text}`, 'INITIATE_FAILED', Provider.Mpamba)
    }
    const data = await res.json() as InitiateResponse
    return {
      txnId:         data.id,
      status:        mapStatus(data.status),
      provider:      Provider.Mpamba,
      amountTambala: req.amountTambala,
    }
  }

  async status(txnId: string): Promise<TxnStatus> {
    const res = await fetch(`${this.baseUrl}/v1/transactions/${txnId}`, {
      headers: { 'Authorization': `ApiKey ${this.apiKey}` },
    })
    if (!res.ok) {
      throw new AdapterError('status check failed', 'STATUS_FAILED', Provider.Mpamba)
    }
    const data = await res.json() as StatusResponse
    return mapStatus(data.status)
  }
}
