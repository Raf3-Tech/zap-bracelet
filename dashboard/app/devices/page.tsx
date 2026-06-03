import { api, formatMWK, type Device } from '../../lib/api'
import { registerDevice } from '../actions'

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

export default async function DevicesPage({
  searchParams,
}: {
  searchParams: { uid?: string; error?: string; registered?: string }
}) {
  let device: Device | null = null
  let lookupError: string | null = null

  if (searchParams.uid) {
    try { device = await api.device(searchParams.uid) } catch (e) { lookupError = String(e) }
  }

  const actionError = searchParams.error ? decodeURIComponent(searchParams.error) : null

  return (
    <>
      <h1 style={{ fontWeight: 700, fontSize: 22, marginBottom: 20 }}>Devices</h1>

      {/* Lookup */}
      <div style={{ ...CARD, marginBottom: 20 }}>
        <h2 style={{ fontWeight: 600, fontSize: 15, marginBottom: 14 }}>Look up bracelet</h2>
        <form method="GET" style={{ display: 'flex', gap: 8 }}>
          <input
            name="uid"
            defaultValue={searchParams.uid ?? ''}
            placeholder="Card UID (e.g. AABBCCDD)"
            style={{ ...MONO_INPUT, flex: 1, maxWidth: 320 }}
          />
          <button type="submit" style={BTN}>Look up</button>
        </form>

        {lookupError && (
          <div style={{ marginTop: 12, color: '#B83A3F', fontSize: 13 }}>{lookupError}</div>
        )}

        {searchParams.registered && (
          <div style={{ marginTop: 12, color: '#7B2FBE', fontWeight: 500, fontSize: 13 }}>
            Device registered successfully.
          </div>
        )}

        {device && (
          <div style={{ marginTop: 20 }}>
            {([
              ['UID',        <span style={{ fontFamily: 'monospace' }}>{device.uid}</span>],
              ['Label',      device.label ?? <span style={{ color: '#94a3b8' }}>—</span>],
              ['Account ID', <span style={{ fontFamily: 'monospace', fontSize: 12 }}>
                               <a href={`/accounts/${device.account_id}`} style={{ color: '#7B2FBE' }}>
                                 {device.account_id}
                               </a>
                             </span>],
              ['Tap amount', device.amount_tambala != null
                ? formatMWK(device.amount_tambala)
                : <span style={{ color: '#94a3b8' }}>not set</span>],
              ['Registered', new Date(device.registered_at).toLocaleString('en-GB')],
            ] as [string, React.ReactNode][]).map(([label, value]) => (
              <div key={label} style={{ display: 'flex', borderTop: '1px solid #f1f5f9', padding: '10px 0', gap: 16 }}>
                <span style={{ color: '#64748b', width: 130, flexShrink: 0, fontWeight: 500, fontSize: 13 }}>{label}</span>
                <span style={{ fontSize: 13 }}>{value}</span>
              </div>
            ))}
          </div>
        )}

        {!device && !lookupError && !searchParams.uid && (
          <p style={{ marginTop: 12, color: '#94a3b8', fontSize: 13 }}>
            Enter a card UID to look up a registered bracelet.
          </p>
        )}
      </div>

      {/* Register */}
      <div style={CARD}>
        <h2 style={{ fontWeight: 600, fontSize: 15, marginBottom: 14 }}>Register new bracelet</h2>

        {actionError && (
          <div style={{ background: '#FFF0F1', border: '1px solid #FFBDC0', color: '#B83A3F', borderRadius: 6, padding: '10px 14px', marginBottom: 14, fontSize: 13 }}>
            {actionError}
          </div>
        )}

        <form action={registerDevice} style={{ display: 'grid', gap: 12, maxWidth: 400 }}>
          <label style={{ fontSize: 13 }}>
            <span style={{ display: 'block', fontWeight: 500, marginBottom: 4, color: '#374151' }}>Card UID *</span>
            <input name="uid" required placeholder="AABBCCDD" style={MONO_INPUT} />
          </label>

          <label style={{ fontSize: 13 }}>
            <span style={{ display: 'block', fontWeight: 500, marginBottom: 4, color: '#374151' }}>Account ID *</span>
            <input name="account_id" required placeholder="UUID" style={MONO_INPUT} />
          </label>

          <label style={{ fontSize: 13 }}>
            <span style={{ display: 'block', fontWeight: 500, marginBottom: 4, color: '#374151' }}>Label (optional)</span>
            <input name="label" placeholder="e.g. John's bracelet" style={INPUT} />
          </label>

          <label style={{ fontSize: 13 }}>
            <span style={{ display: 'block', fontWeight: 500, marginBottom: 4, color: '#374151' }}>Default tap amount (MWK, optional)</span>
            <input name="amount_mwk" type="number" step="0.01" min="0" placeholder="e.g. 500" style={INPUT} />
          </label>

          <div>
            <button type="submit" style={BTN}>Register bracelet</button>
          </div>
        </form>
      </div>
    </>
  )
}
