import { api, formatMWK, type Transaction } from '../../lib/api'
import { StatusBadge } from '../components/StatusBadge'

const TABLE: React.CSSProperties = { width: '100%', borderCollapse: 'collapse', fontSize: 13 }
const TH: React.CSSProperties = { textAlign: 'left', padding: '8px 12px', color: '#64748b', fontWeight: 600, borderBottom: '1px solid #e2e8f0' }
const TD: React.CSSProperties = { padding: '10px 12px', borderBottom: '1px solid #f1f5f9' }

export default async function TransactionsPage() {
  let txns: Transaction[] = []
  let error: string | null = null
  try { txns = await api.transactions(200) } catch (e) { error = String(e) }

  return (
    <>
      <h1 style={{ fontWeight: 700, fontSize: 22, marginBottom: 20 }}>Transactions</h1>

      {error && (
        <div style={{ background: '#FFF0F1', border: '1px solid #FFBDC0', color: '#B83A3F', borderRadius: 8, padding: '12px 16px', marginBottom: 20 }}>
          {error}
        </div>
      )}

      <div style={{ background: '#fff', border: '1px solid #e2e8f0', borderRadius: 10, overflow: 'hidden' }}>
        <table style={TABLE}>
          <thead style={{ background: '#f8fafc' }}>
            <tr>
              {['Transaction ID', 'Device UID', 'Provider', 'Amount (MWK)', 'Status', 'Ext ID', 'Created'].map(h => (
                <th key={h} style={TH}>{h}</th>
              ))}
            </tr>
          </thead>
          <tbody>
            {txns.length === 0 && !error && (
              <tr><td colSpan={7} style={{ ...TD, color: '#94a3b8', textAlign: 'center', padding: 32 }}>No transactions yet</td></tr>
            )}
            {txns.map(t => (
              <tr key={t.id} style={{ cursor: 'pointer' }}>
                <td style={{ ...TD, fontFamily: 'monospace', fontSize: 11 }}>
                  <a href={`/transactions/${t.id}`} style={{ color: '#7B2FBE' }}>{t.id}</a>
                </td>
                <td style={{ ...TD, fontFamily: 'monospace', fontSize: 12 }}>{t.device_uid}</td>
                <td style={TD}>{t.provider}</td>
                <td style={{ ...TD, fontVariantNumeric: 'tabular-nums', textAlign: 'right' }}>{formatMWK(t.amount_tambala)}</td>
                <td style={TD}><StatusBadge status={t.status} /></td>
                <td style={{ ...TD, fontFamily: 'monospace', fontSize: 11, color: '#64748b' }}>{t.txn_id_ext ?? '—'}</td>
                <td style={{ ...TD, color: '#64748b', whiteSpace: 'nowrap', fontSize: 12 }}>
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
