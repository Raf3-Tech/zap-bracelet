import { api, formatMWK, type Transaction } from '../../lib/api'
import { StatusBadge } from '../components/StatusBadge'

export default async function TransactionsPage() {
  let txns: Transaction[] = []
  let error: string | null = null
  try { txns = await api.transactions(200) } catch (e) { error = String(e) }

  return (
    <>
      <div className="kicker">LEDGER · ALL PROVIDERS</div>
      <h1 className="page-head">Transactions</h1>

      {error && <div className="alert alert--error">{error}</div>}

      <div className="panel reveal">
        <div className="panel-head">
          Transaction log
          <span className="meta">{txns.length} rows</span>
        </div>
        <table className="tbl">
          <thead>
            <tr>
              {['Transaction ID', 'Device UID', 'Provider', 'Amount (MWK)', 'Status', 'Ext ID', 'Created'].map(h => (
                <th key={h}>{h}</th>
              ))}
            </tr>
          </thead>
          <tbody>
            {txns.length === 0 && !error && (
              <tr><td colSpan={7} className="empty">› no transactions logged</td></tr>
            )}
            {txns.map((t, i) => (
              <tr key={t.id} className="reveal" style={{ animationDelay: `${i * 18}ms` }}>
                <td><a className="lead" href={`/transactions/${t.id}`}>{t.id}</a></td>
                <td className="mono">{t.device_uid}</td>
                <td className="cap">{t.provider}</td>
                <td className="num">{formatMWK(t.amount_tambala)}</td>
                <td><StatusBadge status={t.status} /></td>
                <td className="mono dim">{t.txn_id_ext ?? '—'}</td>
                <td className="dim">
                  {new Date(t.created_at).toLocaleString('en-GB', { dateStyle: 'short', timeStyle: 'medium' })}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </>
  )
}
