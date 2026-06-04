import { loginAction } from '../account/actions'

export const dynamic = 'force-dynamic'

export default function LoginPage({ searchParams }: { searchParams: { error?: string } }) {
  const error = searchParams.error ? decodeURIComponent(searchParams.error) : null

  return (
    <div style={{ maxWidth: 420, margin: '4vh auto 0' }}>
      <div className="kicker">CUSTOMER ACCESS</div>
      <h1 className="page-head">Log in</h1>

      <div className="panel reveal">
        <div className="panel-head">Authenticate</div>
        <div className="panel-body">
          {error && <div className="alert alert--error">{error}</div>}
          <form action={loginAction} className="form-grid" style={{ maxWidth: '100%' }}>
            <label className="field">
              <span>Phone number</span>
              <input name="phone" required placeholder="+265 999 000 000" className="input" />
            </label>
            <label className="field">
              <span>PIN</span>
              <input name="pin" required type="password" inputMode="numeric" placeholder="••••" className="input mono" />
            </label>
            <div><button type="submit" className="btn">Log in</button></div>
          </form>
          <p className="note">› no account yet? <a href="/signup">create one ›</a></p>
        </div>
      </div>
    </div>
  )
}
