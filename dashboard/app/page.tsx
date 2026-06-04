import { api, formatMWK, type Transaction } from '../lib/api'
import { StatusBadge } from './components/StatusBadge'

function getStats(txns: Transaction[]) {
  const total   = txns.length
  const success = txns.filter(t => t.status === 'success').length
  const failed  = txns.filter(t => t.status === 'failed').length
  const revenue = txns.filter(t => t.status === 'success')
                      .reduce((s, t) => s + t.amount_tambala, 0)
  const rate = total ? Math.round((success / total) * 100) : 0
  return { total, success, failed, revenue, rate }
}

export default async function OverviewPage() {
  let txns: Transaction[] = []
  let error: string | null = null

  try {
    txns = await api.transactions(200)
  } catch (e) {
    error = String(e)
  }

  const stats = getStats(txns)
  const recent = txns.slice(0, 10)

  return (
    <>
      <div className="kicker">SYS · LIVE LEDGER · MWK</div>
      <h1 className="page-head">Overview</h1>

      {error && <div className="alert alert--error">backend unreachable — {error}</div>}

      <div className="stat-grid">
        <Stat label="Total taps"   value={stats.total.toString()}   delay={0} />
        <Stat label="Successful"   value={stats.success.toString()} bar={stats.total ? stats.success / stats.total : 0} delay={60} />
        <Stat label="Revenue"      value={formatMWK(stats.revenue)} accent delay={120} />
        <Stat label="Success rate" value={stats.total ? `${stats.rate}%` : '—'} bar={stats.rate / 100} delay={180} />
      </div>

      <div className="panel reveal" style={{ animationDelay: '240ms' }}>
        <div className="panel-head">
          Recent transactions
          <span className="meta">{recent.length} / {stats.total} shown</span>
        </div>
        {recent.length === 0 ? (
          <div className="panel-body"><span className="dim">› no transactions logged</span></div>
        ) : (
          <table className="tbl">
            <thead>
              <tr>{['ID', 'Device UID', 'Provider', 'Amount', 'Status', 'Time'].map(h => <th key={h}>{h}</th>)}</tr>
            </thead>
            <tbody>
              {recent.map((t, i) => (
                <tr key={t.id} className="reveal" style={{ animationDelay: `${260 + i * 30}ms` }}>
                  <td><a className="lead" href={`/transactions/${t.id}`}>{t.id.slice(0, 8)}…</a></td>
                  <td className="mono">{t.device_uid}</td>
                  <td className="cap">{t.provider}</td>
                  <td className="num">{formatMWK(t.amount_tambala)}</td>
                  <td><StatusBadge status={t.status} /></td>
                  <td className="dim">
                    {new Date(t.created_at).toLocaleString('en-GB', { dateStyle: 'short', timeStyle: 'short' })}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>
    </>
  )
}

function Stat({
  label, value, accent, bar, delay,
}: {
  label: string; value: string; accent?: boolean; bar?: number; delay: number
}) {
  return (
    <div className={`stat reveal${accent ? ' accent' : ''}`} style={{ animationDelay: `${delay}ms` }}>
      <div className="stat-label">{label}</div>
      <div className="stat-value">{value}</div>
      {bar != null && (
        <div className="stat-bar"><i style={{ width: `${Math.round(bar * 100)}%` }} /></div>
      )}
    </div>
  )
}
