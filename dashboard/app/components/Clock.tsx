'use client'
import { useEffect, useState } from 'react'

/** Live UTC-ish wall clock for the top status line. Hydration-safe: renders
    a stable placeholder on first paint, then ticks once mounted. */
export function Clock() {
  const [now, setNow] = useState<string | null>(null)

  useEffect(() => {
    const tick = () =>
      setNow(new Date().toLocaleTimeString('en-GB', { hour12: false }))
    tick()
    const id = setInterval(tick, 1000)
    return () => clearInterval(id)
  }, [])

  return <span className="mono">{now ?? '--:--:--'}</span>
}
