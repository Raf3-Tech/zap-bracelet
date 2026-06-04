'use server'
import { cookies } from 'next/headers'
import { redirect } from 'next/navigation'
import { revalidatePath } from 'next/cache'
import { meFetch, SESSION_COOKIE } from '../../lib/session'
import { parseMWK } from '../../lib/api'

const BACKEND = process.env.BACKEND_URL ?? 'http://localhost:8080'

function enc(s: string) { return encodeURIComponent(s) }

async function errorMessage(res: Response): Promise<string> {
  const data = await res.json().catch(() => ({}))
  return (data as { error?: string }).error ?? `HTTP ${res.status}`
}

/** Shared signup/login → set cookie → /account. `path` is the backend route. */
async function authenticate(path: string, body: unknown, redirectOnError: string) {
  const res = await fetch(`${BACKEND}${path}`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(body),
    cache: 'no-store',
  })
  if (!res.ok) {
    const data = await res.json().catch(() => ({}))
    redirect(`${redirectOnError}?error=${enc((data as { error?: string }).error ?? `HTTP ${res.status}`)}`)
  }
  const { token } = (await res.json()) as { token: string }
  cookies().set(SESSION_COOKIE, token, {
    httpOnly: true,
    sameSite: 'lax',
    path: '/',
    maxAge: 60 * 60 * 24 * 30,
  })
  return token
}

// ── Auth ─────────────────────────────────────────────────────────────────────

export async function signupAction(formData: FormData) {
  const phone    = (formData.get('phone') as string).trim()
  const provider = formData.get('provider') as string
  const pin      = (formData.get('pin') as string).trim()
  const uid      = ((formData.get('uid') as string) || '').trim().toUpperCase()
  const amount_tambala = parseMWK(formData.get('amount_mwk') as string)

  await authenticate('/api/auth/signup', { phone, provider, pin }, '/signup')

  // Optionally claim the first bracelet during onboarding.
  if (uid) {
    const res = await meFetch('/api/me/devices', {
      method: 'POST',
      body: JSON.stringify({ uid, label: null, amount_tambala }),
    })
    if (!res.ok) {
      redirect(`/account/bracelets?error=${enc('account created, but bracelet claim failed: ' + (await errorMessage(res)))}`)
    }
  }
  redirect('/account')
}

export async function loginAction(formData: FormData) {
  const phone = (formData.get('phone') as string).trim()
  const pin   = (formData.get('pin') as string).trim()
  await authenticate('/api/auth/login', { phone, pin }, '/login')
  redirect('/account')
}

// ── Bracelets ─────────────────────────────────────────────────────────────────

export async function claimBracelet(formData: FormData) {
  const uid   = (formData.get('uid') as string).trim().toUpperCase()
  const label = ((formData.get('label') as string) || '').trim() || null
  const amount_tambala = parseMWK(formData.get('amount_mwk') as string)

  const res = await meFetch('/api/me/devices', {
    method: 'POST',
    body: JSON.stringify({ uid, label, amount_tambala }),
  })
  if (!res.ok) redirect(`/account/bracelets?error=${enc(await errorMessage(res))}`)
  revalidatePath('/account/bracelets')
  redirect('/account/bracelets?ok=claimed')
}

export async function updateBracelet(formData: FormData) {
  const uid   = (formData.get('uid') as string).trim().toUpperCase()
  const label = ((formData.get('label') as string) || '').trim() || null
  const amount_tambala = parseMWK(formData.get('amount_mwk') as string)

  const res = await meFetch(`/api/me/devices/${enc(uid)}`, {
    method: 'PATCH',
    body: JSON.stringify({ label, amount_tambala }),
  })
  if (!res.ok) redirect(`/account/bracelets?error=${enc(await errorMessage(res))}`)
  revalidatePath('/account/bracelets')
  redirect('/account/bracelets?ok=updated')
}

export async function setFrozen(formData: FormData) {
  const uid    = (formData.get('uid') as string).trim().toUpperCase()
  const frozen = formData.get('frozen') === 'true'

  const res = await meFetch(`/api/me/devices/${enc(uid)}`, {
    method: 'PATCH',
    body: JSON.stringify({ frozen }),
  })
  if (!res.ok) redirect(`/account/bracelets?error=${enc(await errorMessage(res))}`)
  revalidatePath('/account/bracelets')
  redirect(`/account/bracelets?ok=${frozen ? 'frozen' : 'unfrozen'}`)
}

export async function deregisterBracelet(formData: FormData) {
  const uid = (formData.get('uid') as string).trim().toUpperCase()
  const res = await meFetch(`/api/me/devices/${enc(uid)}`, { method: 'DELETE' })
  if (!res.ok) redirect(`/account/bracelets?error=${enc(await errorMessage(res))}`)
  revalidatePath('/account/bracelets')
  redirect('/account/bracelets?ok=removed')
}

// ── Security ───────────────────────────────────────────────────────────────────

export async function changePin(formData: FormData) {
  const current_pin = (formData.get('current_pin') as string).trim()
  const new_pin     = (formData.get('new_pin') as string).trim()
  const res = await meFetch('/api/me/pin', {
    method: 'POST',
    body: JSON.stringify({ current_pin, new_pin }),
  })
  if (!res.ok) redirect(`/account/security?error=${enc(await errorMessage(res))}`)
  redirect('/account/security?ok=pin')
}

export async function updateLimits(formData: FormData) {
  const daily_limit_tambala   = parseMWK(formData.get('daily_limit_mwk') as string)
  const pin_threshold_tambala = parseMWK(formData.get('pin_threshold_mwk') as string)
  const res = await meFetch('/api/me/limits', {
    method: 'PATCH',
    body: JSON.stringify({ daily_limit_tambala, pin_threshold_tambala }),
  })
  if (!res.ok) redirect(`/account/security?error=${enc(await errorMessage(res))}`)
  redirect('/account/security?ok=limits')
}

export async function updateProfile(formData: FormData) {
  const phone    = (formData.get('phone') as string).trim()
  const provider = formData.get('provider') as string
  const res = await meFetch('/api/me', {
    method: 'PATCH',
    body: JSON.stringify({ phone, provider }),
  })
  if (!res.ok) redirect(`/account/security?error=${enc(await errorMessage(res))}`)
  redirect('/account/security?ok=profile')
}

// ── WiFi ───────────────────────────────────────────────────────────────────────

export async function buyWifi(formData: FormData) {
  const device_mac       = (formData.get('device_mac') as string).trim()
  const duration_minutes = parseInt((formData.get('duration_minutes') as string) || '0', 10)
  const res = await meFetch('/api/me/wifi', {
    method: 'POST',
    body: JSON.stringify({ device_mac, duration_minutes }),
  })
  if (!res.ok) redirect(`/account/wifi?error=${enc(await errorMessage(res))}`)
  const data = (await res.json()) as { token: string; expires_at: string }
  redirect(`/account/wifi?ok=1&token=${enc(data.token)}&expires=${enc(data.expires_at)}`)
}
