import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { AirtelAdapter } from '../airtel.js'
import { AdapterError, Provider } from '../types.js'

const TOKEN_RESP = { access_token: 'tok-abc', expires_in: 3600 }

const INITIATE_OK = {
  data:   { transaction: { id: 'txn-001', status: 'TP' } },
  status: { code: '200', message: 'Success', result_code: 'DP00800001006', success: true },
}

const STATUS_OK = {
  data:   { transaction: { status: 'TS' } },
  status: { success: true, message: 'Success', result_code: 'DP00800001006' },
}

function mockFetch(...responses: object[]) {
  let i = 0
  return vi.fn().mockImplementation(() => {
    const body = responses[i++] ?? responses[responses.length - 1]
    return Promise.resolve({
      ok:   true,
      json: () => Promise.resolve(body),
      text: () => Promise.resolve(JSON.stringify(body)),
    })
  })
}

function mockFetchFail(status = 500, body = 'internal error') {
  return vi.fn().mockResolvedValue({
    ok:   false,
    json: () => Promise.resolve({}),
    text: () => Promise.resolve(body),
    status,
  })
}

beforeEach(() => {
  process.env['AIRTEL_BASE_URL']     = 'https://airtel.example'
  process.env['AIRTEL_CLIENT_ID']    = 'cid'
  process.env['AIRTEL_CLIENT_SECRET'] = 'csec'
})

afterEach(() => {
  vi.restoreAllMocks()
  delete process.env['AIRTEL_BASE_URL']
  delete process.env['AIRTEL_CLIENT_ID']
  delete process.env['AIRTEL_CLIENT_SECRET']
})

describe('AirtelAdapter', () => {
  describe('provider()', () => {
    it('returns Airtel', () => {
      expect(new AirtelAdapter().provider()).toBe(Provider.Airtel)
    })
  })

  describe('initiate()', () => {
    it('returns pending PaymentResult on success', async () => {
      vi.stubGlobal('fetch', mockFetch(TOKEN_RESP, INITIATE_OK))
      const result = await new AirtelAdapter().initiate({
        provider:      Provider.Airtel,
        amountTambala: 150000n,
        phoneNumber:   '265991234567',
        reference:     'ref-1',
      })
      expect(result.txnId).toBe('txn-001')
      expect(result.status).toBe('pending')
      expect(result.provider).toBe(Provider.Airtel)
      expect(result.amountTambala).toBe(150000n)
    })

    it('converts tambala to MWK decimal in the request body', async () => {
      const fetchMock = mockFetch(TOKEN_RESP, INITIATE_OK)
      vi.stubGlobal('fetch', fetchMock)
      await new AirtelAdapter().initiate({
        provider:      Provider.Airtel,
        amountTambala: 1050n,
        phoneNumber:   '265991234567',
        reference:     'ref-2',
      })
      const [, initiateCall] = fetchMock.mock.calls
      const body = JSON.parse(initiateCall![1]!.body as string)
      expect(body.transaction.amount).toBe('10.50')
    })

    it('throws AdapterError when initiate HTTP fails', async () => {
      vi.stubGlobal('fetch', vi.fn()
        .mockResolvedValueOnce({ ok: true, json: () => Promise.resolve(TOKEN_RESP), text: () => Promise.resolve('') })
        .mockResolvedValueOnce({ ok: false, text: () => Promise.resolve('bad gateway'), status: 502 }))
      await expect(new AirtelAdapter().initiate({
        provider:      Provider.Airtel,
        amountTambala: 100n,
        phoneNumber:   '265991234567',
        reference:     'ref-3',
      })).rejects.toBeInstanceOf(AdapterError)
    })

    it('throws AdapterError when provider returns success=false', async () => {
      const failResp = {
        data:   { transaction: { id: '', status: '' } },
        status: { code: '400', message: 'Rejected', result_code: 'DP00800001001', success: false },
      }
      vi.stubGlobal('fetch', mockFetch(TOKEN_RESP, failResp))
      await expect(new AirtelAdapter().initiate({
        provider:      Provider.Airtel,
        amountTambala: 100n,
        phoneNumber:   '265991234567',
        reference:     'ref-4',
      })).rejects.toMatchObject({ code: 'DP00800001001' })
    })

    it('throws AdapterError when token fetch fails', async () => {
      vi.stubGlobal('fetch', mockFetchFail())
      await expect(new AirtelAdapter().initiate({
        provider:      Provider.Airtel,
        amountTambala: 100n,
        phoneNumber:   '265991234567',
        reference:     'ref-5',
      })).rejects.toMatchObject({ code: 'AUTH_FAILED' })
    })
  })

  describe('status()', () => {
    it('maps TS → success', async () => {
      vi.stubGlobal('fetch', mockFetch(TOKEN_RESP, STATUS_OK))
      expect(await new AirtelAdapter().status('txn-001')).toBe('success')
    })

    it('maps TF → failed', async () => {
      const resp = { data: { transaction: { status: 'TF' } }, status: { success: true, message: 'ok', result_code: '0' } }
      vi.stubGlobal('fetch', mockFetch(TOKEN_RESP, resp))
      expect(await new AirtelAdapter().status('txn-001')).toBe('failed')
    })

    it('throws AdapterError on HTTP error', async () => {
      vi.stubGlobal('fetch', vi.fn()
        .mockResolvedValueOnce({ ok: true, json: () => Promise.resolve(TOKEN_RESP), text: () => Promise.resolve('') })
        .mockResolvedValueOnce({ ok: false, text: () => Promise.resolve('err'), status: 500 }))
      await expect(new AirtelAdapter().status('txn-bad')).rejects.toMatchObject({ code: 'STATUS_FAILED' })
    })
  })

  describe('token caching', () => {
    it('reuses token across two calls', async () => {
      const fetchMock = mockFetch(TOKEN_RESP, INITIATE_OK, STATUS_OK)
      vi.stubGlobal('fetch', fetchMock)
      const adapter = new AirtelAdapter()
      await adapter.initiate({ provider: Provider.Airtel, amountTambala: 100n, phoneNumber: '265', reference: 'r1' })
      await adapter.status('txn-001')
      const tokenCalls = fetchMock.mock.calls.filter(c => (c[0] as string).includes('/auth/'))
      expect(tokenCalls).toHaveLength(1)
    })
  })
})
