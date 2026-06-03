'use client'
import { usePathname } from 'next/navigation'

export function NavLink({ href, label }: { href: string; label: string }) {
  const path = usePathname()
  const active = href === '/' ? path === '/' : path.startsWith(href)
  return (
    <a
      href={href}
      style={{
        color: active ? '#f1f5f9' : '#94a3b8',
        fontSize: 13,
        fontWeight: active ? 600 : 500,
        borderBottom: active ? '2px solid #B66DFF' : '2px solid transparent',
        paddingBottom: 2,
      }}
    >
      {label}
    </a>
  )
}
