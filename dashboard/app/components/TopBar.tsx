'use client'
import { usePathname } from 'next/navigation'
import { NavLink } from './NavLink'
import { Clock } from './Clock'

const OPERATOR = [
  { href: '/',             label: 'Overview' },
  { href: '/transactions', label: 'Transactions' },
  { href: '/devices',      label: 'Devices' },
  { href: '/accounts',     label: 'Accounts' },
]

const PORTAL = [
  { href: '/account',          label: 'Overview' },
  { href: '/account/bracelets', label: 'Bracelets' },
  { href: '/account/security', label: 'Security' },
  { href: '/account/wifi',     label: 'WiFi' },
]

export function TopBar() {
  const path = usePathname()
  const isAuth = path === '/login' || path === '/signup'
  const isPortal = path.startsWith('/account')

  return (
    <nav className="topbar">
      <span className="brand">
        ⚡ZAP<span className="slash">//</span>
        <span className="live">{isPortal || isAuth ? 'my.account' : 'payments.live'}</span>
        <i className="cursor" />
      </span>

      {!isAuth && (
        <div className="nav">
          {(isPortal ? PORTAL : OPERATOR).map(l => (
            <NavLink key={l.href} href={l.href} label={l.label} />
          ))}
        </div>
      )}

      <div className="statusline">
        {isAuth ? (
          <a className="navlink" href={path === '/login' ? '/signup' : '/login'}>
            {path === '/login' ? 'Sign up' : 'Log in'}
          </a>
        ) : isPortal ? (
          <>
            <a className="navlink" href="/logout">Log out</a>
            <Clock />
          </>
        ) : (
          <>
            <a className="navlink" href="/login">Customer login</a>
            <span className="rec"><i className="dot" />REC</span>
            <Clock />
          </>
        )}
      </div>
    </nav>
  )
}
