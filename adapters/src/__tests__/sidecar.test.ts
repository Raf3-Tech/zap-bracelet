import { describe, it, expect, vi, beforeEach } from 'vitest'
import request from 'supertest'
import { createApp } from '../sidecar.js'
import { AdapterError, Provider } from '../types.js'
import type { PaymentAdapter, PaymentResult, TxnStatus } from '../types.js'
import type { AfrimaxAdapter } from '../afrimax.js'

// Minimal mock for AfrimaxAdapter (only the WifiAdapter surface used by sidecar)
function mockWifi(result: { token: string; expiresAt: string } | Error): AfrimaxAdapter {
  return {
    startSession: result instanceof Error
      ? vi.fn().mockRejectedValue(result)
      : vi.fn().mockResolvedValue(result),
  } as unknown as AfrimaxAdapter
}

function mockPayment(provider: Provider, overrides: Partial<{
  initiate: () => Promise<PaymentResult>
  status: () => Promise<TxnStatus>
}>): PaymentAdapter {
  return {
    provider: () => provider,
    initiate: overrides.initiate ?? vi.fn().mockResolvedValue({
      txnId:         'txn-001',
      status:        'pending' as TxnStatus,
      provider,
      amountTambala: 150000n,
    }),
    status: overrides.status ?? vi.fn().mockResolvedValue('success' as TxnStatus),
  }
}

function makeAdapters(overrides?: { airtel?: PaymentAdapter; mpamba?: PaymentAdapter }) {
  return new Map<Provider, PaymentAdapter>([
    [Provider.Airtel,  overrides?.airtel  ?? mockPayment(Provider.Airtel, {})],
    [Provider.Mpamba,  overrides?.mpamba  ?? mockPayment(Provider.Mpamba, {})],
  ])
}

beforeEach(() => {
  vi.restoreAllMocks()
})

describe('POST /payment/initiate', () => {
  it('routes to Airtel and returns snake_case PaymentResult', async () => {
    const app = createApp(makeAdapters(), mockWifi({ token: 't', expiresAt: 'e' }))
    const res = await request(app)
      .post('/payment/initiate')
      .send({ provider: 'airtel', amount_tambala: 150000, phone_number: '265991234567', reference: 'ref-1' })
    expect(res.status).toBe(200)
    expect(res.body.txn_id).toBe('txn-001')
    expect(res.body.status).toBe('pending')
    expect(res.body.provider).toBe('airtel')
    expect(res.body.amount_tambala).toBe(150000)
  })

  it('routes to Mpamba', async () => {
    const mpamba = mockPayment(Provider.Mpamba, {
      initiate: vi.fn().mockResolvedValue({
        txnId: 'mpamba-001', status: 'pending' as TxnStatus, provider: Provider.Mpamba, amountTambala: 200000n,
      }),
    })
    const app = createApp(makeAdapters({ mpamba }), mockWifi({ token: 't', expiresAt: 'e' }))
    const res = await request(app)
      .post('/payment/initiate')
      .send({ provider: 'mpamba', amount_tambala: 200000, phone_number: '265881234567', reference: 'ref-2' })
    expect(res.status).toBe(200)
    expect(res.body.txn_id).toBe('mpamba-001')
    expect(res.body.provider).toBe('mpamba')
  })

  it('converts amount_tambala number → bigint and back without loss', async () => {
    let capturedTambala: bigint | undefined
    const airtel = mockPayment(Provider.Airtel, {
      initiate: vi.fn().mockImplementation(async (req) => {
        capturedTambala = req.amountTambala
        return { txnId: 'x', status: 'pending' as TxnStatus, provider: Provider.Airtel, amountTambala: req.amountTambala }
      }),
    })
    const app = createApp(makeAdapters({ airtel }), mockWifi({ token: 't', expiresAt: 'e' }))
    await request(app)
      .post('/payment/initiate')
      .send({ provider: 'airtel', amount_tambala: 999999, phone_number: '265', reference: 'r' })
    expect(capturedTambala).toBe(999999n)
  })

  it('returns 400 when required fields are missing', async () => {
    const app = createApp(makeAdapters(), mockWifi({ token: 't', expiresAt: 'e' }))
    const res = await request(app).post('/payment/initiate').send({ provider: 'airtel' })
    expect(res.status).toBe(400)
  })

  it('returns 400 for unknown provider', async () => {
    const app = createApp(makeAdapters(), mockWifi({ token: 't', expiresAt: 'e' }))
    const res = await request(app)
      .post('/payment/initiate')
      .send({ provider: 'unknown', amount_tambala: 100, phone_number: '265', reference: 'r' })
    expect(res.status).toBe(400)
    expect(res.body.code).toBe('UNKNOWN_PROVIDER')
  })

  it('propagates AdapterError as 502', async () => {
    const airtel = mockPayment(Provider.Airtel, {
      initiate: vi.fn().mockRejectedValue(new AdapterError('rejected', 'INITIATE_FAILED', Provider.Airtel)),
    })
    const app = createApp(makeAdapters({ airtel }), mockWifi({ token: 't', expiresAt: 'e' }))
    const res = await request(app)
      .post('/payment/initiate')
      .send({ provider: 'airtel', amount_tambala: 100, phone_number: '265', reference: 'r' })
    expect(res.status).toBe(502)
    expect(res.body.code).toBe('INITIATE_FAILED')
  })
})

describe('POST /payment/status', () => {
  it('returns status from the correct adapter', async () => {
    const app = createApp(makeAdapters(), mockWifi({ token: 't', expiresAt: 'e' }))
    const res = await request(app)
      .post('/payment/status')
      .send({ provider: 'airtel', txn_id: 'txn-001' })
    expect(res.status).toBe(200)
    expect(res.body.status).toBe('success')
  })

  it('returns 400 when fields are missing', async () => {
    const app = createApp(makeAdapters(), mockWifi({ token: 't', expiresAt: 'e' }))
    const res = await request(app).post('/payment/status').send({ provider: 'airtel' })
    expect(res.status).toBe(400)
  })

  it('propagates AdapterError as 502', async () => {
    const mpamba = mockPayment(Provider.Mpamba, {
      status: vi.fn().mockRejectedValue(new AdapterError('timeout', 'STATUS_FAILED', Provider.Mpamba)),
    })
    const app = createApp(makeAdapters({ mpamba }), mockWifi({ token: 't', expiresAt: 'e' }))
    const res = await request(app)
      .post('/payment/status')
      .send({ provider: 'mpamba', txn_id: 'txn-x' })
    expect(res.status).toBe(502)
  })
})

describe('POST /wifi/session', () => {
  it('returns token and expires_at', async () => {
    const app = createApp(makeAdapters(), mockWifi({ token: 'wifi-tok', expiresAt: '2026-06-01T00:00:00Z' }))
    const res = await request(app)
      .post('/wifi/session')
      .send({ device_mac: 'AA:BB:CC:DD:EE:FF', duration_minutes: 60 })
    expect(res.status).toBe(200)
    expect(res.body.token).toBe('wifi-tok')
    expect(res.body.expires_at).toBe('2026-06-01T00:00:00Z')
  })

  it('returns 400 when fields are missing', async () => {
    const app = createApp(makeAdapters(), mockWifi({ token: 't', expiresAt: 'e' }))
    const res = await request(app).post('/wifi/session').send({ device_mac: 'AA:BB' })
    expect(res.status).toBe(400)
  })

  it('propagates AdapterError as 502', async () => {
    const app = createApp(
      makeAdapters(),
      mockWifi(new AdapterError('session failed', 'SESSION_FAILED', Provider.Afrimax)),
    )
    const res = await request(app)
      .post('/wifi/session')
      .send({ device_mac: 'AA:BB', duration_minutes: 30 })
    expect(res.status).toBe(502)
    expect(res.body.code).toBe('SESSION_FAILED')
  })
})
