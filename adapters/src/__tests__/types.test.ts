import { describe, it, expect } from 'vitest'
import { Provider, AdapterError } from '../types.js'

describe('Provider', () => {
  it('defines Airtel, Mpamba, and Afrimax', () => {
    expect(Provider.Airtel).toBe('airtel')
    expect(Provider.Mpamba).toBe('mpamba')
    expect(Provider.Afrimax).toBe('afrimax')
  })
})

describe('AdapterError', () => {
  it('stores provider, code, and message', () => {
    const err = new AdapterError('timeout', 'TIMEOUT_001', Provider.Airtel)
    expect(err.message).toBe('timeout')
    expect(err.code).toBe('TIMEOUT_001')
    expect(err.provider).toBe(Provider.Airtel)
    expect(err.name).toBe('AdapterError')
  })

  it('is an instance of Error', () => {
    const err = new AdapterError('bad gateway', 'GW_502', Provider.Mpamba)
    expect(err).toBeInstanceOf(Error)
  })
})
