import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { MpambaAdapter } from '../mpamba.js'
import { AdapterError, Provider } from '../types.js'

function mockFetch(body: object, ok = true) {
  return vi.fn().mockResolvedValue({
    ok,
    json: () => Promise.resolve(body),
    text: () => Promise.resolve(ok ? '' : JSON.stringify(body)),
  })
}

beforeEach(() => {
  process.env['MPAMBA_BASE_URL'] = 'https://mpamba.example'
  process.env['MPAMBA_API_KEY']  = 'test-key'
})

afterEach(() => {
  vi.restoreAllMocks()
  delete process.env['MPAMBA_BASE_URL']
  delete process.env['MPAMBA_API_KEY']
})

describe('MpambaAdapter', () => {
  describe('provider()', () => {
    it('returns Mpamba', () => {
      expect(new MpambaAdapter().provider()).toBe(Provider.Mpamba)
    })
  })

  describe('initiate()', () => {
    it('returns PaymentResult with correct fields', async () => {
      vi.stubGlobal('fetch', mockFetch({ id: 'mpamba-001', status: 'pending' }))
      const result = await new MpambaAdapter().initiate({
        provider:      Provider.Mpamba,
        amountTambala: 200000n,
        phoneNumber:   '265881234567',
        reference:     'ref-m1',
      })
      expect(result.txnId).toBe('mpamba-001')
      expect(result.status).toBe('pending')
      expect(result.provider).toBe(Provider.Mpamba)
      expect(result.amountTambala).toBe(200000n)
    })

    it('converts tambala to MWK decimal in request body', async () => {
      const fetchMock = mockFetch({ id: 'x', status: 'pending' })
      vi.stubGlobal('fetch', fetchMock)
      await new MpambaAdapter().initiate({
        provider:      Provider.Mpamba,
        amountTambala: 550n,
        phoneNumber:   '265881234567',
        reference:     'ref-m2',
      })
      const body = JSON.parse(fetchMock.mock.calls[0]![1]!.body as string)
      expect(body.amount).toBe('5.50')
      expect(body.currency).toBe('MWK')
    })

    it('maps "completed" status to success', async () => {
      vi.stubGlobal('fetch', mockFetch({ id: 'x', status: 'completed' }))
      const result = await new MpambaAdapter().initiate({
        provider:      Provider.Mpamba,
        amountTambala: 100n,
        phoneNumber:   '265',
        reference:     'r',
      })
      expect(result.status).toBe('success')
    })

    it('throws AdapterError on HTTP failure', async () => {
      vi.stubGlobal('fetch', mockFetch({ error: 'bad' }, false))
      await expect(new MpambaAdapter().initiate({
        provider:      Provider.Mpamba,
        amountTambala: 100n,
        phoneNumber:   '265',
        reference:     'r',
      })).rejects.toBeInstanceOf(AdapterError)
    })

    it('sends Authorization header with ApiKey scheme', async () => {
      const fetchMock = mockFetch({ id: 'x', status: 'pending' })
      vi.stubGlobal('fetch', fetchMock)
      await new MpambaAdapter().initiate({
        provider:      Provider.Mpamba,
        amountTambala: 100n,
        phoneNumber:   '265',
        reference:     'r',
      })
      expect(fetchMock.mock.calls[0]![1]!.headers['Authorization']).toBe('ApiKey test-key')
    })
  })

  describe('status()', () => {
    it('maps "successful" → success', async () => {
      vi.stubGlobal('fetch', mockFetch({ status: 'successful' }))
      expect(await new MpambaAdapter().status('mpamba-001')).toBe('success')
    })

    it('maps "reversed" → cancelled', async () => {
      vi.stubGlobal('fetch', mockFetch({ status: 'reversed' }))
      expect(await new MpambaAdapter().status('mpamba-001')).toBe('cancelled')
    })

    it('maps unknown string → pending', async () => {
      vi.stubGlobal('fetch', mockFetch({ status: 'processing' }))
      expect(await new MpambaAdapter().status('mpamba-001')).toBe('pending')
    })

    it('throws AdapterError on HTTP failure', async () => {
      vi.stubGlobal('fetch', mockFetch({}, false))
      await expect(new MpambaAdapter().status('bad-id'))
        .rejects.toMatchObject({ code: 'STATUS_FAILED', provider: Provider.Mpamba })
    })
  })
})
