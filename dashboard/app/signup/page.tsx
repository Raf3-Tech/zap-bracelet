import { signupAction } from '../account/actions'

export const dynamic = 'force-dynamic'

export default function SignupPage({ searchParams }: { searchParams: { error?: string } }) {
  const error = searchParams.error ? decodeURIComponent(searchParams.error) : null

  return (
    <div style={{ maxWidth: 480, margin: '4vh auto 0' }}>
      <div className="kicker">NEW BRACELET · SETUP</div>
      <h1 className="page-head">Get started</h1>
      <p className="page-sub">Create your account, then claim the bracelet you just bought.</p>

      <div className="panel reveal">
        <div className="panel-head">
          Onboarding
          <span className="meta">1 · account &nbsp; 2 · bracelet</span>
        </div>
        <div className="panel-body">
          {error && <div className="alert alert--error">{error}</div>}

          <form action={signupAction} className="form-grid" style={{ maxWidth: '100%' }}>
            <div className="kicker" style={{ marginBottom: 0 }}>1 · ACCOUNT</div>
            <label className="field">
              <span>Phone number *</span>
              <input name="phone" required placeholder="+265 999 000 000" className="input" />
            </label>
            <label className="field">
              <span>Mobile-money provider *</span>
              <select name="provider" required className="select">
                <option value="airtel">Airtel Money</option>
                <option value="mpamba">TNM Mpamba</option>
              </select>
            </label>
            <label className="field">
              <span>Choose a PIN * (4–12 digits)</span>
              <input name="pin" required type="password" inputMode="numeric" minLength={4} maxLength={12} placeholder="••••" className="input mono" />
            </label>

            <div className="kicker" style={{ margin: '6px 0 0' }}>2 · BRACELET (OPTIONAL)</div>
            <label className="field">
              <span>Bracelet UID (printed on the band)</span>
              <input name="uid" placeholder="AABBCCDD" className="input mono" />
            </label>
            <label className="field">
              <span>Default tap amount — MWK</span>
              <input name="amount_mwk" type="number" step="0.01" min="0" placeholder="e.g. 500" className="input" />
            </label>

            <div><button type="submit" className="btn">Create account</button></div>
          </form>
          <p className="note">› already registered? <a href="/login">log in ›</a></p>
        </div>
      </div>
    </div>
  )
}
