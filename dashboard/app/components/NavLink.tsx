'use client'
import { usePathname } from 'next/navigation'

export function NavLink({ href, label }: { href: string; label: string }) {
  const path = usePathname()
  const active = href === '/' ? path === '/' : path.startsWith(href)
  return (
    <a href={href} className={active ? 'navlink active' : 'navlink'}>
      {label}
    </a>
  )
}
