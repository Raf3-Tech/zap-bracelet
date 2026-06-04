import { NextResponse } from 'next/server'
import { cookies } from 'next/headers'
import { meFetch, SESSION_COOKIE } from '../../lib/session'

export const dynamic = 'force-dynamic'

export async function GET(request: Request) {
  // Best-effort server-side session invalidation, then drop the cookie.
  await meFetch('/api/auth/logout', { method: 'POST' }).catch(() => {})
  cookies().delete(SESSION_COOKIE)
  return NextResponse.redirect(new URL('/login', request.url))
}
