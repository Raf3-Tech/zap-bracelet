export enum Provider {
  Airtel  = 'airtel',
  Mpamba  = 'mpamba',
  Afrimax = 'afrimax',
}

export type TxnStatus = 'pending' | 'success' | 'failed' | 'cancelled'

/** All amounts in tambala (1 MWK = 100 tambala). Never use floats. */
export interface PaymentRequest {
  provider:       Provider
  amountTambala:  bigint
  phoneNumber:    string
  reference:      string
}

export interface PaymentResult {
  txnId:         string
  status:        TxnStatus
  provider:      Provider
  amountTambala: bigint
}

export interface SessionRequest {
  durationMinutes: number
  deviceMac:       string
}

export interface SessionResult {
  token:     string
  expiresAt: string
}

export class AdapterError extends Error {
  constructor(
    message: string,
    public readonly code: string,
    public readonly provider: Provider,
  ) {
    super(message)
    this.name = 'AdapterError'
  }
}

export interface PaymentAdapter {
  initiate(req: PaymentRequest): Promise<PaymentResult>
  status(txnId: string): Promise<TxnStatus>
  provider(): Provider
}

export interface WifiAdapter {
  startSession(req: SessionRequest): Promise<SessionResult>
}
