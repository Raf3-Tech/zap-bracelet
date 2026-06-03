import type { Metadata } from 'next'
import { NavLink } from './components/NavLink'
import './globals.css'

export const metadata: Metadata = {
  title: 'ZAP Dashboard',
  description: 'Zero-friction Access & Payment — Afrimax WiFi & mobile money for Malawi',
}

const NAV_STYLE: React.CSSProperties = {
  background: '#1e293b',
  color: '#f1f5f9',
  padding: '0 24px',
  display: 'flex',
  alignItems: 'center',
  gap: 32,
  height: 52,
  position: 'sticky',
  top: 0,
  zIndex: 10,
}

const LOGO_STYLE: React.CSSProperties = {
  fontWeight: 700,
  fontSize: 18,
  letterSpacing: '-0.5px',
  color: '#B66DFF',
}


export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html lang="en">
      <body>
        <nav style={NAV_STYLE}>
          <span style={LOGO_STYLE}>⚡ ZAP</span>
          <NavLink href="/"             label="Overview" />
          <NavLink href="/transactions" label="Transactions" />
          <NavLink href="/devices"      label="Devices" />
          <NavLink href="/accounts"     label="Accounts" />
        </nav>
        <main style={{ padding: '28px 24px', maxWidth: 1100, margin: '0 auto' }}>
          {children}
        </main>
      </body>
    </html>
  )
}
