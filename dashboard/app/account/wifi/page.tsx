import { requireMe } from '../../../lib/session'
import { buyWifi } from '../actions'

export const dynamic = 'force-dynamic'

const DURATIONS = [
  { v: 60,   label: '1 hour' },
  { v: 360,  label: '6 hours' },
  { v: 1440, label: '1 day' },
  { v: 10080, label: '1 week' },
]

export default async function WifiPage({
  searchParams,
}: {
  searchParams: { error?: string; ok?: string; token?: string; expires?: string }
}) {
  await requireMe()
  const error = searchParams.error ? decodeURIComponent(searchParams.error) : null
  const token = searchParams.token ? decodeURIComponent(searchParams.token) : null
  const expires = searchParams.expires ? decodeURIComponent(searchParams.expires) : null

  return (
    <>
      <div className="kicker">ACCESS · AFRIMAX WIFI</div>
      <h1 className="page-head">WiFi</h1>
      <p className="page-sub">Buy or extend an Afrimax WiFi session for a device on the mesh.</p>

      {error && <div className="alert alert--error">{error}</div>}
      {searchParams.ok && token && (
        <div className="alert alert--ok">session started — token {token}{expires ? `, expires ${new Date(expires).toLocaleString('en-GB')}` : ''}</div>
      )}

      <div className="panel reveal">
        <div className="panel-head">Start a session</div>
        <div className="panel-body">
          <form action={buyWifi} className="form-grid">
            <label className="field">
              <span>Device MAC address *</span>
              <input name="device_mac" required placeholder="AA:BB:CC:DD:EE:FF" className="input mono" />
            </label>
            <label className="field">
              <span>Duration *</span>
              <select name="duration_minutes" required className="select" defaultValue="60">
                {DURATIONS.map(d => <option key={d.v} value={d.v}>{d.label}</option>)}
              </select>
            </label>
            <div><button type="submit" className="btn">Start session</button></div>
          </form>
        </div>
      </div>
    </>
  )
}
