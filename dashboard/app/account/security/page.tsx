import { requireMe } from '../../../lib/session'
import { changePin, updateLimits, updateProfile } from '../actions'

export const dynamic = 'force-dynamic'

const OK_MSG: Record<string, string> = {
  pin: 'PIN changed', limits: 'spending controls updated', profile: 'profile updated',
}

export default async function SecurityPage({
  searchParams,
}: {
  searchParams: { error?: string; ok?: string }
}) {
  const me = await requireMe()
  const error = searchParams.error ? decodeURIComponent(searchParams.error) : null
  const ok = searchParams.ok ? OK_MSG[searchParams.ok] ?? null : null

  const dailyMwk = me.daily_limit_tambala != null ? (me.daily_limit_tambala / 100).toString() : ''
  const thrMwk   = me.pin_threshold_tambala != null ? (me.pin_threshold_tambala / 100).toString() : ''

  return (
    <>
      <div className="kicker">SECURITY · CONTROLS</div>
      <h1 className="page-head">Security</h1>

      {error && <div className="alert alert--error">{error}</div>}
      {ok && <div className="alert alert--ok">{ok}</div>}

      <div className="stack">
        {/* Spending controls */}
        <div className="panel reveal">
          <div className="panel-head">Spending controls</div>
          <div className="panel-body">
            <p className="note" style={{ marginTop: 0, marginBottom: 14 }}>
              › leave a field blank to remove that limit. Taps above the PIN threshold prompt for your PIN at the reader.
            </p>
            <form action={updateLimits} className="form-grid">
              <label className="field">
                <span>Daily spending cap — MWK</span>
                <input name="daily_limit_mwk" type="number" step="0.01" min="0" defaultValue={dailyMwk} placeholder="no cap" className="input" />
              </label>
              <label className="field">
                <span>Require PIN above — MWK</span>
                <input name="pin_threshold_mwk" type="number" step="0.01" min="0" defaultValue={thrMwk} placeholder="never" className="input" />
              </label>
              <div><button type="submit" className="btn">Save controls</button></div>
            </form>
          </div>
        </div>

        {/* Change PIN */}
        <div className="panel reveal" style={{ animationDelay: '60ms' }}>
          <div className="panel-head">Change PIN</div>
          <div className="panel-body">
            <form action={changePin} className="form-grid">
              <label className="field">
                <span>Current PIN</span>
                <input name="current_pin" required type="password" inputMode="numeric" className="input mono" />
              </label>
              <label className="field">
                <span>New PIN (4–12 digits)</span>
                <input name="new_pin" required type="password" inputMode="numeric" minLength={4} maxLength={12} className="input mono" />
              </label>
              <div><button type="submit" className="btn">Update PIN</button></div>
            </form>
          </div>
        </div>

        {/* Profile */}
        <div className="panel reveal" style={{ animationDelay: '120ms' }}>
          <div className="panel-head">Profile</div>
          <div className="panel-body">
            <form action={updateProfile} className="form-grid">
              <label className="field">
                <span>Phone number</span>
                <input name="phone" required defaultValue={me.phone} className="input" />
              </label>
              <label className="field">
                <span>Mobile-money provider</span>
                <select name="provider" required defaultValue={me.provider} className="select">
                  <option value="airtel">Airtel Money</option>
                  <option value="mpamba">TNM Mpamba</option>
                </select>
              </label>
              <div><button type="submit" className="btn">Save profile</button></div>
            </form>
          </div>
        </div>
      </div>
    </>
  )
}
