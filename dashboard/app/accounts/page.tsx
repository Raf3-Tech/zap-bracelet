import { api, type Account } from '../../lib/api'
import { createAccount } from '../actions'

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

  const accountRows: [string, React.ReactNode][] = account ? [
    ['ID',       <span className="mono">{account.id}</span>],
    ['Phone',    account.phone],
    ['Provider', <span className="cap">{account.provider}</span>],
    ['Created',  new Date(account.created_at).toLocaleString('en-GB')],
  ] : []

  return (
    <>
      <div className="kicker">CUSTOMERS · WALLETS</div>
      <h1 className="page-head">Accounts</h1>

      <div className="stack">
        {/* Lookup */}
        <div className="panel reveal">
          <div className="panel-head">Look up account</div>
          <div className="panel-body">
            <form method="GET" className="row">
              <input
                name="id"
                defaultValue={searchParams.id ?? ''}
                placeholder="account UUID"
                className="input mono"
                style={{ flex: 1, maxWidth: 400 }}
              />
              <button type="submit" className="btn">Look up</button>
            </form>

            {lookupError && <div className="note" style={{ color: 'var(--fail)' }}>{lookupError}</div>}

            {account && (
              <>
                <div className="kv" style={{ marginTop: 18 }}>
                  {accountRows.map(([label, value]) => (
                    <div key={label} className="kv-row">
                      <span className="kv-key">{label}</span>
                      <span className="kv-val">{value}</span>
                    </div>
                  ))}
                </div>
                <div className="note">
                  <a href={`/accounts/${account.id}`}>view full account ›</a>
                </div>
              </>
            )}

            {!account && !lookupError && !searchParams.id && (
              <p className="note">› enter an account UUID to look up a registered account</p>
            )}
          </div>
        </div>

        {/* Create */}
        <div className="panel reveal" style={{ animationDelay: '80ms' }}>
          <div className="panel-head">Create new account</div>
          <div className="panel-body">
            {actionError && <div className="alert alert--error">{actionError}</div>}

            <form action={createAccount} className="form-grid">
              <label className="field">
                <span>Phone number *</span>
                <input name="phone" required placeholder="+265 999 000 000" className="input" />
              </label>
              <label className="field">
                <span>Provider *</span>
                <select name="provider" required className="select">
                  <option value="airtel">Airtel Money</option>
                  <option value="mpamba">TNM Mpamba</option>
                </select>
              </label>
              <div><button type="submit" className="btn">Create account</button></div>
            </form>
          </div>
        </div>
      </div>
    </>
  )
}
