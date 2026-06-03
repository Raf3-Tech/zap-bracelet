import type { Transaction } from '../../lib/api'

function bgColor(s: Transaction['status']) {
  return { pending: '#EEF3FF', success: '#F3EAFF', failed: '#FFF0F1', cancelled: '#f1f5f9' }[s]
}

function textColor(s: Transaction['status']) {
  return { pending: '#3358B8', success: '#7B2FBE', failed: '#B83A3F', cancelled: '#6b7280' }[s]
}

export function StatusBadge({ status }: { status: Transaction['status'] }) {
  return (
    <span style={{
      display: 'inline-block',
      padding: '2px 8px',
      borderRadius: 99,
      fontSize: 11,
      fontWeight: 600,
      background: bgColor(status),
      color: textColor(status),
      textTransform: 'capitalize',
    }}>
      {status}
    </span>
  )
}
