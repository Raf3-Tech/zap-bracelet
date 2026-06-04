import type { Transaction } from '../../lib/api'

const LABEL: Record<Transaction['status'], string> = {
  pending:   'PEND',
  success:   'OK',
  failed:    'FAIL',
  cancelled: 'CXL',
}

export function StatusBadge({ status }: { status: Transaction['status'] }) {
  return <span className={`badge badge--${status}`}>{LABEL[status]}</span>
}
