import { cookies } from 'next/headers'
import { redirect } from 'next/navigation'
import type { Account, Device, Transaction } from './api'

const BACKEND = process.env.BACKEND_URL ?? 'http://localhost:8080'
export const SESSION_COOKIE = 'zap_session'

/** The bearer token from the session cookie, if any. */
export function getToken(): string | undefined {
  return cookies().get(SESSION_COOKIE)?.value
}

/** Authenticated fetch against the backend. Adds the bearer token (if present)
 *  and never caches — the portal is always live, per-customer data. */
export async function meFetch(path: string, init: RequestInit = {}): Promise<Response> {
  const token = getToken()
  const headers = new Headers(init.headers)
  headers.set('Content-Type', 'application/json')
  if (token) headers.set('Authorization', `Bearer ${token}`)
  return fetch(`${BACKEND}${path}`, { ...init, headers, cache: 'no-store' })
}

/** Load the current account, redirecting unauthenticated visitors to /login. */
export async function requireMe(): Promise<Account> {
  if (!getToken()) redirect('/login')
  const res = await meFetch('/api/me')
  if (res.status === 401) redirect('/login')
  if (!res.ok) throw new Error(`GET /api/me → ${res.status}`)
  return res.json() as Promise<Account>
}

export async function myDevices(): Promise<Device[]> {
  const res = await meFetch('/api/me/devices')
  if (!res.ok) return []
  return res.json() as Promise<Device[]>
}

export async function myTransactions(): Promise<Transaction[]> {
  const res = await meFetch('/api/me/transactions')
  if (!res.ok) return []
  return res.json() as Promise<Transaction[]>
}
