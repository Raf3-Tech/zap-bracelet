import { requireMe, myDevices } from '../../../lib/session'
import { formatMWK, type Device } from '../../../lib/api'
import {
  claimBracelet, updateBracelet, setFrozen, deregisterBracelet,
} from '../actions'

export const dynamic = 'force-dynamic'

const OK_MSG: Record<string, string> = {
  claimed: 'bracelet claimed', updated: 'bracelet updated',
  frozen: 'bracelet frozen', unfrozen: 'bracelet unfrozen', removed: 'bracelet removed',
}

export default async function BraceletsPage({
  searchParams,
}: {
  searchParams: { error?: string; ok?: string }
}) {
  await requireMe()
  const devices = await myDevices()
  const error = searchParams.error ? decodeURIComponent(searchParams.error) : null
  const ok = searchParams.ok ? OK_MSG[searchParams.ok] ?? null : null

  return (
    <>
      <div className="kicker">FLEET · MY BRACELETS</div>
      <h1 className="page-head">Bracelets</h1>

      {error && <div className="alert alert--error">{error}</div>}
      {ok && <div className="alert alert--ok">{ok}</div>}

      <div className="stack">
        {devices.map((d, i) => (
          <BraceletCard key={d.uid} d={d} delay={i * 60} />
        ))}

        {devices.length === 0 && (
          <div className="panel reveal">
            <div className="panel-body"><span className="dim">› you have no bracelets yet</span></div>
          </div>
        )}

        {/* Claim */}
        <div className="panel reveal">
          <div className="panel-head">Claim a new bracelet</div>
          <div className="panel-body">
            <form action={claimBracelet} className="form-grid">
              <label className="field">
                <span>Bracelet UID * (printed on the band)</span>
                <input name="uid" required placeholder="AABBCCDD" className="input mono" />
              </label>
              <label className="field">
                <span>Label (optional)</span>
                <input name="label" placeholder="e.g. My wrist" className="input" />
              </label>
              <label className="field">
                <span>Default tap amount — MWK (optional)</span>
                <input name="amount_mwk" type="number" step="0.01" min="0" placeholder="e.g. 500" className="input" />
              </label>
              <div><button type="submit" className="btn">Claim bracelet</button></div>
            </form>
          </div>
        </div>
      </div>
    </>
  )
}

function BraceletCard({ d, delay }: { d: Device; delay: number }) {
  return (
    <div className="panel reveal" style={{ animationDelay: `${delay}ms` }}>
      <div className="panel-head">
        <span className="mono">{d.uid}</span>
        <span className="meta">
          {d.frozen
            ? <span className="badge badge--failed">FROZEN</span>
            : <span className="badge badge--success">ACTIVE</span>}
        </span>
      </div>
      <div className="panel-body">
        <div className="kv" style={{ marginBottom: 16 }}>
          <div className="kv-row"><span className="kv-key">Label</span><span className="kv-val">{d.label ?? <span className="dim">—</span>}</span></div>
          <div className="kv-row"><span className="kv-key">Tap amount</span><span className="kv-val">{d.amount_tambala != null ? <strong>{formatMWK(d.amount_tambala)}</strong> : <span className="dim">not set</span>}</span></div>
          <div className="kv-row"><span className="kv-key">Registered</span><span className="kv-val">{new Date(d.registered_at).toLocaleString('en-GB')}</span></div>
        </div>

        {/* Edit label + amount */}
        <form action={updateBracelet} className="row" style={{ flexWrap: 'wrap', gap: 8, marginBottom: 12 }}>
          <input type="hidden" name="uid" value={d.uid} />
          <input name="label" defaultValue={d.label ?? ''} placeholder="label" className="input" style={{ flex: '1 1 160px' }} />
          <input name="amount_mwk" type="number" step="0.01" min="0"
                 defaultValue={d.amount_tambala != null ? (d.amount_tambala / 100).toString() : ''}
                 placeholder="amount MWK" className="input" style={{ flex: '1 1 120px' }} />
          <button type="submit" className="btn">Save</button>
        </form>

        {/* Freeze / unfreeze + deregister */}
        <div className="row" style={{ gap: 8 }}>
          <form action={setFrozen}>
            <input type="hidden" name="uid" value={d.uid} />
            <input type="hidden" name="frozen" value={d.frozen ? 'false' : 'true'} />
            <button type="submit" className="btn" style={{ background: 'transparent', color: 'var(--pend)', borderColor: 'var(--pend)' }}>
              {d.frozen ? 'Unfreeze' : 'Freeze (lost)'}
            </button>
          </form>
          <form action={deregisterBracelet}>
            <input type="hidden" name="uid" value={d.uid} />
            <button type="submit" className="btn" style={{ background: 'transparent', color: 'var(--fail)', borderColor: 'var(--fail)' }}>
              Deregister
            </button>
          </form>
        </div>
      </div>
    </div>
  )
}
