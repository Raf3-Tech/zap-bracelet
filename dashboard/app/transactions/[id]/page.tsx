import { api, formatMWK } from '../../../lib/api'
import { StatusBadge } from '../../components/StatusBadge'
import { notFound } from 'next/navigation'

const ROW: React.CSSProperties = {
  display: 'flex',
  borderBottom: '1px solid #f1f5f9',
  padding: '12px 0',
  gap: 16,
}
const LABEL: React.CSSProperties = { color: '#64748b', width: 160, flexShrink: 0, fontWeight: 500 }
const VALUE: React.CSSProperties = { fontFamily: 'monospace', fontSize: 13 }

export default async function TxnDetailPage({ params }: { params: { id: string } }) {
  let txn
  try { txn = await api.transaction(params.id) } catch { notFound() }

  const rows: [string, React.ReactNode][] = [
    ['ID',          <span style={VALUE}>{txn.id}</span>],
    ['Status',      <StatusBadge status={txn.status} />],
    ['Provider',    txn.provider],
    ['Amount',      formatMWK(txn.amount_tambala)],
    ['Device UID',  <span style={VALUE}>{txn.device_uid}</span>],
    ['Account ID',  <span style={VALUE}>{txn.account_id}</span>],
    ['Ext TXN ID',  <span style={VALUE}>{txn.txn_id_ext ?? '—'}</span>],
    ['Created',     new Date(txn.created_at).toLocaleString('en-GB')],
    ['Updated',     new Date(txn.updated_at).toLocaleString('en-GB')],
  ]

  return (
    <>
      <a href="/transactions" style={{ color: '#7B2FBE', fontSize: 13 }}>← Back to transactions</a>
      <h1 style={{ fontWeight: 700, fontSize: 22, margin: '16px 0 20px' }}>Transaction detail</h1>

      <div style={{ background: '#fff', border: '1px solid #e2e8f0', borderRadius: 10, padding: '4px 24px' }}>
        {rows.map(([label, value]) => (
          <div key={label} style={ROW}>
            <span style={LABEL}>{label}</span>
            <span>{value}</span>
          </div>
        ))}
      </div>
    </>
  )
}
