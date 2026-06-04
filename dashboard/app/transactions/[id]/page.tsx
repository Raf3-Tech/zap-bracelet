import { api, formatMWK } from '../../../lib/api'
import { StatusBadge } from '../../components/StatusBadge'
import { notFound } from 'next/navigation'

export default async function TxnDetailPage({ params }: { params: { id: string } }) {
  let txn
  try { txn = await api.transaction(params.id) } catch { notFound() }

  const rows: [string, React.ReactNode][] = [
    ['ID',          <span className="mono">{txn.id}</span>],
    ['Status',      <StatusBadge status={txn.status} />],
    ['Provider',    <span className="cap">{txn.provider}</span>],
    ['Amount',      <strong>{formatMWK(txn.amount_tambala)}</strong>],
    ['Device UID',  <span className="mono">{txn.device_uid}</span>],
    ['Account ID',  <a className="mono" href={`/accounts/${txn.account_id}`}>{txn.account_id}</a>],
    ['Ext TXN ID',  <span className="mono dim">{txn.txn_id_ext ?? '—'}</span>],
    ['Created',     new Date(txn.created_at).toLocaleString('en-GB')],
    ['Updated',     new Date(txn.updated_at).toLocaleString('en-GB')],
  ]

  return (
    <>
      <a href="/transactions" className="backlink">‹ back to transactions</a>
      <div className="kicker">TXN · DETAIL</div>
      <h1 className="page-head">Transaction</h1>

      <div className="panel reveal">
        <div className="panel-head">
          Record
          <span className="meta">{txn.id.slice(0, 8)}</span>
        </div>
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
    </>
  )
}
