import { api, formatMWK, type Transaction } from '../../../lib/api'
import { StatusBadge } from '../../components/StatusBadge'
import { notFound } from 'next/navigation'

export default async function AccountDetailPage({
  params,
  searchParams,
}: {
  params: { id: string }
  searchParams: { created?: string }
}) {
  let account
  try { account = await api.account(params.id) } catch { notFound() }

  let txns: Transaction[] = []
  try { txns = await api.transactionsByAccount(params.id, 100) } catch { /* backend may be down */ }

  const revenue = txns.filter(t => t.status === 'success').reduce((s, t) => s + t.amount_tambala, 0)

  const rows: [string, React.ReactNode][] = [
    ['Phone',    account.phone],
    ['Provider', <span className="cap">{account.provider}</span>],
    ['Revenue',  <strong>{formatMWK(revenue)}</strong>],
    ['Taps',     txns.length],
    ['Created',  new Date(account.created_at).toLocaleString('en-GB')],
  ]

  return (
    <>
      <a href="/accounts" className="backlink">‹ back to accounts</a>
      <div className="kicker">ACCOUNT · DETAIL</div>
      <h1 className="page-head">Account</h1>
      <p className="page-sub mono">{account.id}</p>

      {searchParams.created && <div className="alert alert--ok">account created</div>}

      <div className="stack">
        <div className="panel reveal">
          <div className="panel-head">Profile</div>
          <div className="panel-body">
            <div className="kv">
              {rows.map(([label, value]) => (
                <div key={label} className="kv-row">
                  <span className="kv-key">{label}</span>
                  <span className="kv-val">{value}</span>
                </div>
              ))}
            </div>
          </div>
        </div>

        <div className="panel reveal" style={{ animationDelay: '80ms' }}>
          <div className="panel-head">
            Transactions
            <span className="meta">{txns.length} rows</span>
          </div>
          <table className="tbl">
            <thead>
              <tr>{['ID', 'Device UID', 'Amount (MWK)', 'Status', 'Created'].map(h => <th key={h}>{h}</th>)}</tr>
            </thead>
            <tbody>
              {txns.length === 0 ? (
                <tr><td colSpan={5} className="empty">› no transactions logged</td></tr>
              ) : txns.map((t, i) => (
                <tr key={t.id} className="reveal" style={{ animationDelay: `${i * 24}ms` }}>
                  <td><a className="lead" href={`/transactions/${t.id}`}>{t.id.slice(0, 8)}…</a></td>
                  <td className="mono">{t.device_uid}</td>
                  <td className="num">{formatMWK(t.amount_tambala)}</td>
                  <td><StatusBadge status={t.status as Transaction['status']} /></td>
                  <td className="dim">
                    {new Date(t.created_at).toLocaleString('en-GB', { dateStyle: 'short', timeStyle: 'short' })}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>
    </>
  )
}
