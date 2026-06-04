import type { Metadata } from 'next'
import { TopBar } from './components/TopBar'
import './globals.css'

export const metadata: Metadata = {
  title: 'ZAP // payments.live',
  description: 'Zero-friction Access & Payment — Afrimax WiFi & mobile money for Malawi',
}

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html lang="en">
      <body>
        <TopBar />
        <main className="shell">{children}</main>
      </body>
    </html>
  )
}
