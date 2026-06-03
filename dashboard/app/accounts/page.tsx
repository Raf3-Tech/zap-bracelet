import { api, type Account } from '../../lib/api'
import { createAccount } from '../actions'

const CARD: React.CSSProperties = {
  background: '#fff',
  border: '1px solid #e2e8f0',
  borderRadius: 10,
  padding: '20px 24px',
}

const INPUT: React.CSSProperties = {
  border: '1px solid #cbd5e1',
  borderRadius: 6,
  padding: '7px 12px',
  fontSize: 13,
  width: '100%',
}

const MONO_INPUT: React.CSSProperties = { ...INPUT, fontFamily: 'monospace' }

const BTN: React.CSSProperties = {
  background: '#B66DFF',
  color: '#fff',
  border: 'none',
  borderRadius: 6,
  padding: '7px 16px',
  fontWeight: 600,
  cursor: 'pointer',
  fontSize: 13,
}

const SELECT: React.CSSProperties = {
  ...INPUT,
  background: '#fff',
  cursor: 'pointer',
}

export default async function AccountsPage({
  searchParams,
}: {
  searchParams: { id?: string; error?: string }
}) {
  let account: Account | null = null
  let lookupError: string | null = null

  if (searchParams.id) {
    try { account = await api.account(searchParams.id) } catch (e) { lookupError = String(e) }
  }

  const actionError = searchParams.error ? decodeURIComponent(searchParams.error) : null

  return (
    <>
      <h1 style={{ fontWeight: 700, fontSize: 22, marginBottom: 20 }}>Accounts</h1>

      {/* Lookup */}
      <div style={{ ...CARD, marginBottom: 20 }}>
        <h2 style={{ fontWeight: 600, fontSize: 15, marginBottom: 14 }}>Look up account</h2>
        <form method="GET" style={{ display: 'flex', gap: 8 }}>
          <input
            name="id"
            defaultValue={searchParams.id ?? ''}
            placeholder="Account UUID"
            style={{ ...MONO_INPUT, flex: 1, maxWidth: 380 }}
          />
          <button type="submit" style={BTN}>Look up</button>
        </form>

        {lookupError && (
          <div style={{ marginTop: 12, color: '#B83A3F', fontSize: 13 }}>{lookupError}</div>
        )}

        {account && (
          <div style={{ marginTop: 20 }}>
            {([
              ['ID',       <span style={{ fontFamily: 'monospace', fontSize: 12 }}>{account.id}</span>],
              ['Phone',    account.phone],
              ['Provider', account.provider],
              ['Created',  new Date(account.created_at).toLocaleString('en-GB')],
            ] as [string, React.ReactNode][]).map(([label, value]) => (
              <div key={label} style={{ display: 'flex', borderTop: '1px solid #f1f5f9', padding: '10px 0', gap: 16 }}>
                <span style={{ color: '#64748b', width: 100, flexShrink: 0, fontWeight: 500, fontSize: 13 }}>{label}</span>
                <span style={{ fontSize: 13 }}>{value}</span>
              </div>
            ))}
            <div style={{ marginTop: 12 }}>
              <a href={`/accounts/${account.id}`} style={{ color: '#7B2FBE', fontSize: 13, fontWeight: 500 }}>
                View full account →
              </a>
            </div>
          </div>
        )}

        {!account && !lookupError && !searchParams.id && (
          <p style={{ marginTop: 12, color: '#94a3b8', fontSize: 13 }}>
            Enter an account UUID to look up a registered account.
          </p>
        )}
      </div>

      {/* Create */}
      <div style={CARD}>
        <h2 style={{ fontWeight: 600, fontSize: 15, marginBottom: 14 }}>Create new account</h2>

        {actionError && (
          <div style={{ background: '#FFF0F1', border: '1px solid #FFBDC0', color: '#B83A3F', borderRadius: 6, padding: '10px 14px', marginBottom: 14, fontSize: 13 }}>
            {actionError}
          </div>
        )}

        <form action={createAccount} style={{ display: 'grid', gap: 12, maxWidth: 360 }}>
          <label style={{ fontSize: 13 }}>
            <span style={{ display: 'block', fontWeight: 500, marginBottom: 4, color: '#374151' }}>Phone number *</span>
            <input name="phone" required placeholder="+265 999 000 000" style={INPUT} />
          </label>

          <label style={{ fontSize: 13 }}>
            <span style={{ display: 'block', fontWeight: 500, marginBottom: 4, color: '#374151' }}>Provider *</span>
            <select name="provider" required style={SELECT}>
              <option value="airtel">Airtel Money</option>
              <option value="mpamba">TNM Mpamba</option>
            </select>
          </label>

          <div>
            <button type="submit" style={BTN}>Create account</button>
          </div>
        </form>
      </div>
    </>
  )
}
