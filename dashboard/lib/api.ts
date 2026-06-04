const BACKEND = process.env.BACKEND_URL ?? 'http://localhost:8080'

export interface Transaction {
  id: string
  device_uid: string
  account_id: string
  provider: 'airtel' | 'mpamba'
  amount_tambala: number
  status: 'pending' | 'success' | 'failed' | 'cancelled'
  txn_id_ext: string | null
  created_at: string
  updated_at: string
}

export interface Device {
  uid: string
  account_id: string
  label: string | null
  registered_at: string
  amount_tambala: number | null
  frozen?: boolean
}

export interface Account {
  id: string
  phone: string
  provider: 'airtel' | 'mpamba'
  created_at: string
  daily_limit_tambala?: number | null
  pin_threshold_tambala?: number | null
}

async function get<T>(path: string): Promise<T> {
  const res = await fetch(`${BACKEND}${path}`, { cache: 'no-store' })
  if (!res.ok) throw new Error(`${res.status} ${path}`)
  return res.json() as Promise<T>
}

export const api = {
  transactions: (limit = 50) =>
    get<Transaction[]>(`/api/transactions?limit=${limit}`),
  transaction: (id: string) =>
    get<Transaction>(`/api/transactions/${id}`),
  transactionsByDevice: (uid: string, limit = 50) =>
    get<Transaction[]>(`/api/transactions?device_uid=${encodeURIComponent(uid)}&limit=${limit}`),
  transactionsByAccount: (accountId: string, limit = 50) =>
    get<Transaction[]>(`/api/transactions?account_id=${encodeURIComponent(accountId)}&limit=${limit}`),
  device: (uid: string) =>
    get<Device>(`/api/devices/${uid}`),
  account: (id: string) =>
    get<Account>(`/api/accounts/${id}`),
}

/** 100 tambala = 1 MWK */
export function formatMWK(tambala: number): string {
  const mwk = tambala / 100
  return `MWK ${mwk.toLocaleString('en-MW', { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`
}

/** Parse an MWK string from a form into integer tambala, or null if blank. */
export function parseMWK(input: string | null | undefined): number | null {
  const s = (input ?? '').trim()
  if (s === '') return null
  const mwk = parseFloat(s)
  if (!isFinite(mwk) || mwk < 0) return null
  return Math.round(mwk * 100)
}

export function statusColor(s: Transaction['status']): string {
  return { pending: '#b45309', success: '#15803d', failed: '#b91c1c', cancelled: '#6b7280' }[s]
}
