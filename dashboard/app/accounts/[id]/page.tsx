import { api, formatMWK, type Transaction } from '../../../lib/api'
import { StatusBadge } from '../../components/StatusBadge'
import { notFound } from 'next/navigation'

const CARD: React.CSSProperties = {
  background: '#fff',
  border: '1px solid #e2e8f0',
  borderRadius: 10,
}

const ROW: React.CSSProperties = { display: 'flex', borderBottom: '1px solid #f1f5f9', padding: '12px 0', gap: 16 }
const LABEL: React.CSSProperties = { color: '#64748b', width: 120, flexShrink: 0, fontWeight: 500, fontSize: 13 }

const TABLE: React.CSSProperties = { width: '100%', borderCollapse: 'collapse', fontSize: 13 }
const TH: React.CSSProperties = { textAlign: 'left', padding: '8px 12px', color: '#64748b', fontWeight: 600, borderBottom: '1px solid #e2e8f0' }
const TD: React.CSSProperties = { padding: '10px 12px', borderBottom: '1px solid #f1f5f9' }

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

  return (
    <>
      <a href="/accounts" style={{ color: '#7B2FBE', fontSize: 13 }}>← Back to accounts</a>
      <h1 style={{ fontWeight: 700, fontSize: 22, margin: '16px 0 4px' }}>Account</h1>
      <p style={{ color: '#64748b', fontSize: 13, marginBottom: 20, fontFamily: 'monospace' }}>{account.id}</p>

      {searchParams.created && (
        <div style={{ background: '#F3EAFF', border: '1px solid #D4AAFF', color: '#7B2FBE', borderRadius: 6, padding: '10px 14px', marginBottom: 20, fontSize: 13 }}>
          Account created successfully.
        </div>
      )}

      {/* Account detail */}
      <div style={{ ...CARD, padding: '4px 24px', marginBottom: 24 }}>
        {([
          ['Phone',    account.phone],
          ['Provider', <span style={{ textTransform: 'capitalize' }}>{account.provider}</span>],
          ['Revenue',  <strong>{formatMWK(revenue)}</strong>],
          ['Taps',     txns.length],
          ['Created',  new Date(account.created_at).toLocaleString('en-GB')],
        ] as [string, React.ReactNode][]).map(([label, value]) => (
          <div key={label} style={ROW}>
            <span style={LABEL}>{label}</span>
            <span style={{ fontSize: 13 }}>{value}</span>
          </div>
        ))}
      </div>

      {/* Linked transactions */}
      <h2 style={{ fontWeight: 600, fontSize: 16, marginBottom: 12 }}>Transactions</h2>
      <div style={{ ...CARD, overflow: 'hidden' }}>
        <table style={TABLE}>
          <thead style={{ background: '#f8fafc' }}>
            <tr>
              {['ID', 'Device UID', 'Amount (MWK)', 'Status', 'Created'].map(h => (
                <th key={h} style={TH}>{h}</th>
              ))}
            </tr>
          </thead>
          <tbody>
            {txns.length === 0 ? (
              <tr>
                <td colSpan={5} style={{ ...TD, color: '#94a3b8', textAlign: 'center', padding: 32 }}>
                  No transactions yet
                </td>
              </tr>
            ) : txns.map(t => (
              <tr key={t.id}>
                <td style={{ ...TD, fontFamily: 'monospace', fontSize: 11 }}>
                  <a href={`/transactions/${t.id}`} style={{ color: '#7B2FBE' }}>
                    {t.id.slice(0, 8)}…
                  </a>
                </td>
                <td style={{ ...TD, fontFamily: 'monospace', fontSize: 12 }}>{t.device_uid}</td>
                <td style={{ ...TD, fontVariantNumeric: 'tabular-nums', textAlign: 'right' }}>
                  {formatMWK(t.amount_tambala)}
                </td>
                <td style={TD}><StatusBadge status={t.status as Transaction['status']} /></td>
                <td style={{ ...TD, color: '#64748b', whiteSpace: 'nowrap', fontSize: 12 }}>
                  {new Date(t.created_at).toLocaleString('en-GB', { dateStyle: 'short', timeStyle: 'short' })}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </>
  )
}
