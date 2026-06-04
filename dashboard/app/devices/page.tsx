import { api, formatMWK, type Device } from '../../lib/api'
import { registerDevice } from '../actions'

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

  const deviceRows: [string, React.ReactNode][] = device ? [
    ['UID',        <span className="mono">{device.uid}</span>],
    ['Label',      device.label ?? <span className="dim">—</span>],
    ['Account ID', <a className="mono" href={`/accounts/${device.account_id}`}>{device.account_id}</a>],
    ['Tap amount', device.amount_tambala != null
      ? <strong>{formatMWK(device.amount_tambala)}</strong>
      : <span className="dim">not set</span>],
    ['Registered', new Date(device.registered_at).toLocaleString('en-GB')],
  ] : []

  return (
    <>
      <div className="kicker">FLEET · NFC BRACELETS</div>
      <h1 className="page-head">Devices</h1>

      <div className="stack">
        {/* Lookup */}
        <div className="panel reveal">
          <div className="panel-head">Look up bracelet</div>
          <div className="panel-body">
            <form method="GET" className="row">
              <input
                name="uid"
                defaultValue={searchParams.uid ?? ''}
                placeholder="card UID (e.g. AABBCCDD)"
                className="input mono"
                style={{ flex: 1, maxWidth: 340 }}
              />
              <button type="submit" className="btn">Look up</button>
            </form>

            {lookupError && <div className="note" style={{ color: 'var(--fail)' }}>{lookupError}</div>}
            {searchParams.registered && <div className="alert alert--ok" style={{ marginTop: 14, marginBottom: 0 }}>device registered</div>}

            {device && (
              <div className="kv" style={{ marginTop: 18 }}>
                {deviceRows.map(([label, value]) => (
                  <div key={label} className="kv-row">
                    <span className="kv-key">{label}</span>
                    <span className="kv-val">{value}</span>
                  </div>
                ))}
              </div>
            )}

            {!device && !lookupError && !searchParams.uid && (
              <p className="note">› enter a card UID to look up a registered bracelet</p>
            )}
          </div>
        </div>

        {/* Register */}
        <div className="panel reveal" style={{ animationDelay: '80ms' }}>
          <div className="panel-head">Register new bracelet</div>
          <div className="panel-body">
            {actionError && <div className="alert alert--error">{actionError}</div>}

            <form action={registerDevice} className="form-grid">
              <label className="field">
                <span>Card UID *</span>
                <input name="uid" required placeholder="AABBCCDD" className="input mono" />
              </label>
              <label className="field">
                <span>Account ID *</span>
                <input name="account_id" required placeholder="UUID" className="input mono" />
              </label>
              <label className="field">
                <span>Label (optional)</span>
                <input name="label" placeholder="e.g. John's bracelet" className="input" />
              </label>
              <label className="field">
                <span>Default tap amount — MWK (optional)</span>
                <input name="amount_mwk" type="number" step="0.01" min="0" placeholder="e.g. 500" className="input" />
              </label>
              <div><button type="submit" className="btn">Register bracelet</button></div>
            </form>
          </div>
        </div>
      </div>
    </>
  )
}
