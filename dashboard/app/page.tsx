import { api, formatMWK, type Transaction } from '../lib/api'
import { StatusBadge } from './components/StatusBadge'

async function getStats(txns: Transaction[]) {
  const total   = txns.length
  const success = txns.filter(t => t.status === 'success').length
  const revenue = txns.filter(t => t.status === 'success')
                      .reduce((s, t) => s + t.amount_tambala, 0)
  return { total, success, revenue }
}

const CARD: React.CSSProperties = {
  background: '#fff',
  border: '1px solid #e2e8f0',
  borderRadius: 10,
  padding: '20px 24px',
}

const STAT_GRID: React.CSSProperties = {
  display: 'grid',
  gridTemplateColumns: 'repeat(auto-fit, minmax(200px, 1fr))',
  gap: 16,
  marginBottom: 28,
}

const TABLE: React.CSSProperties = {
  width: '100%',
  borderCollapse: 'collapse',
  fontSize: 13,
}

const TH: React.CSSProperties = {
  textAlign: 'left',
  padding: '8px 12px',
  color: '#64748b',
  fontWeight: 600,
  borderBottom: '1px solid #e2e8f0',
  whiteSpace: 'nowrap',
}

const TD: React.CSSProperties = {
  padding: '10px 12px',
  borderBottom: '1px solid #f1f5f9',
}

export default async function OverviewPage() {
  let txns: Transaction[] = []
  let error: string | null = null

  try {
    txns = await api.transactions(200)
  } catch (e) {
    error = String(e)
  }

  const stats = await getStats(txns)
  const recent = txns.slice(0, 10)

  return (
    <>
      <h1 style={{ fontWeight: 700, fontSize: 22, marginBottom: 20 }}>Overview</h1>

      {error && (
        <div style={{ ...CARD, background: '#FFF0F1', borderColor: '#FFBDC0', color: '#B83A3F', marginBottom: 20 }}>
          Backend unreachable — {error}
        </div>
      )}

      <div style={STAT_GRID}>
        <StatCard label="Total taps" value={stats.total.toString()} />
        <StatCard label="Successful" value={stats.success.toString()} />
        <StatCard label="Revenue" value={formatMWK(stats.revenue)} accent />
        <StatCard
          label="Success rate"
          value={stats.total ? `${Math.round(stats.success / stats.total * 100)}%` : '—'}
        />
      </div>

      <div style={{ ...CARD }}>
        <h2 style={{ fontWeight: 600, fontSize: 15, marginBottom: 16 }}>Recent transactions</h2>
        {recent.length === 0 ? (
          <p style={{ color: '#94a3b8' }}>No transactions yet.</p>
        ) : (
          <table style={TABLE}>
            <thead>
              <tr>
                {['ID', 'Device UID', 'Provider', 'Amount', 'Status', 'Time'].map(h => (
                  <th key={h} style={TH}>{h}</th>
                ))}
              </tr>
            </thead>
            <tbody>
              {recent.map(t => (
                <tr key={t.id}>
                  <td style={TD}>
                    <a href={`/transactions/${t.id}`} style={{ color: '#7B2FBE', fontFamily: 'monospace', fontSize: 11 }}>
                      {t.id.slice(0, 8)}…
                    </a>
                  </td>
                  <td style={{ ...TD, fontFamily: 'monospace', fontSize: 12 }}>{t.device_uid}</td>
                  <td style={TD}>{t.provider}</td>
                  <td style={{ ...TD, fontVariantNumeric: 'tabular-nums' }}>{formatMWK(t.amount_tambala)}</td>
                  <td style={TD}>
                    <StatusBadge status={t.status} />
                  </td>
                  <td style={{ ...TD, color: '#64748b', whiteSpace: 'nowrap' }}>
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

function StatCard({ label, value, accent }: { label: string; value: string; accent?: boolean }) {
  return (
    <div style={CARD}>
      <div style={{ color: '#64748b', fontSize: 12, fontWeight: 600, textTransform: 'uppercase', letterSpacing: '0.05em', marginBottom: 6 }}>
        {label}
      </div>
      <div style={{ fontSize: 26, fontWeight: 700, color: accent ? '#B66DFF' : '#0f172a', fontVariantNumeric: 'tabular-nums' }}>
        {value}
      </div>
    </div>
  )
}

