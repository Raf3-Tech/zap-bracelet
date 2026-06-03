'use server'
import { redirect } from 'next/navigation'

const BACKEND = process.env.BACKEND_URL ?? 'http://localhost:8080'

async function post(path: string, body: unknown): Promise<[Response, unknown]> {
  const res = await fetch(`${BACKEND}${path}`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(body),
  })
  const data = await res.json().catch(() => ({}))
  return [res, data]
}

function errMsg(data: unknown, status: number): string {
  return encodeURIComponent(
    (data as { error?: string }).error ?? `HTTP ${status}`
  )
}

export async function registerDevice(formData: FormData) {
  const uid         = (formData.get('uid') as string).trim().toUpperCase()
  const account_id  = (formData.get('account_id') as string).trim()
  const label       = ((formData.get('label') as string) || '').trim() || null
  const amount_str  = ((formData.get('amount_mwk') as string) || '').trim()
  const amount_tambala = amount_str ? Math.round(parseFloat(amount_str) * 100) : null

  const [res, data] = await post('/api/devices', { uid, account_id, label, amount_tambala })
  if (!res.ok) redirect(`/devices?error=${errMsg(data, res.status)}`)
  redirect(`/devices?uid=${encodeURIComponent(uid)}&registered=1`)
}

export async function createAccount(formData: FormData) {
  const phone    = (formData.get('phone') as string).trim()
  const provider = formData.get('provider') as string

  const [res, data] = await post('/api/accounts', { phone, provider })
  if (!res.ok) redirect(`/accounts?error=${errMsg(data, res.status)}`)
  redirect(`/accounts/${(data as { id: string }).id}?created=1`)
}
