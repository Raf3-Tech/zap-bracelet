import { requireMe, myDevices, myTransactions } from '../../lib/session'
import { formatMWK } from '../../lib/api'
import { StatusBadge } from '../components/StatusBadge'

export const dynamic = 'force-dynamic'

export default async function AccountOverview() {
  const [me, devices, txns] = await Promise.all([requireMe(), myDevices(), myTransactions()])

  const spentToday = txns
    .filter(t => (t.status === 'success' || t.status === 'pending') && isToday(t.created_at))
    .reduce((s, t) => s + t.amount_tambala, 0)
  const active = devices.filter(d => !d.frozen).length
  const recent = txns.slice(0, 8)

  return (
    <>
      <div className="kicker">SIGNED IN · {me.phone}</div>
      <h1 className="page-head">My account</h1>

      <div className="stat-grid">
        <Stat label="Bracelets" value={`${active}/${devices.length}`} sub="active / total" />
        <Stat label="Spent today" value={formatMWK(spentToday)} accent />
        <Stat label="Daily cap" value={me.daily_limit_tambala != null ? formatMWK(me.daily_limit_tambala) : 'none'} />
        <Stat label="Provider" value={me.provider.toUpperCase()} />
      </div>

      <div className="panel reveal" style={{ animationDelay: '120ms' }}>
        <div className="panel-head">
          Recent activity
          <span className="meta"><a href="/account/bracelets">manage bracelets ›</a></span>
        </div>
        {recent.length === 0 ? (
          <div className="panel-body"><span className="dim">› no taps yet — claim a bracelet to begin</span></div>
        ) : (
          <table className="tbl">
            <thead><tr>{['Device', 'Amount', 'Status', 'When'].map(h => <th key={h}>{h}</th>)}</tr></thead>
            <tbody>
              {recent.map((t, i) => (
                <tr key={t.id} className="reveal" style={{ animationDelay: `${140 + i * 30}ms` }}>
                  <td className="mono">{t.device_uid}</td>
                  <td className="num">{formatMWK(t.amount_tambala)}</td>
                  <td><StatusBadge status={t.status} /></td>
                  <td className="dim">{new Date(t.created_at).toLocaleString('en-GB', { dateStyle: 'short', timeStyle: 'short' })}</td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>
    </>
  )
}

function isToday(iso: string): boolean {
  const d = new Date(iso), n = new Date()
  return d.getFullYear() === n.getFullYear() && d.getMonth() === n.getMonth() && d.getDate() === n.getDate()
}

function Stat({ label, value, sub, accent }: { label: string; value: string; sub?: string; accent?: boolean }) {
  return (
    <div className={`stat reveal${accent ? ' accent' : ''}`}>
      <div className="stat-label">{label}</div>
      <div className="stat-value">{value}</div>
      {sub && <div className="stat-label" style={{ margin: '8px 0 0' }}>{sub}</div>}
    </div>
  )
}
