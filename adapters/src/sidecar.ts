import { fileURLToPath } from 'url'
import express from 'express'
import type { Request, Response } from 'express'
import { AfrimaxAdapter } from './afrimax.js'
import { AirtelAdapter } from './airtel.js'
import { MpambaAdapter } from './mpamba.js'
import { AdapterError, Provider } from './types.js'
import type { PaymentAdapter, SessionRequest } from './types.js'

// Wire shapes — snake_case throughout so Rust serde defaults work without rename directives.
interface InitiateBody {
  provider:       string
  amount_tambala: number
  phone_number:   string
  reference:      string
}

interface StatusBody {
  provider: string
  txn_id:   string
}

interface WifiSessionBody {
  device_mac:       string
  duration_minutes: number
}

function pickAdapter(provider: string, map: Map<Provider, PaymentAdapter>): PaymentAdapter {
  const adapter = map.get(provider as Provider)
  if (!adapter) {
    throw new AdapterError(`unknown provider: ${provider}`, 'UNKNOWN_PROVIDER', Provider.Airtel)
  }
  return adapter
}

function errorStatus(err: AdapterError): number {
  if (err.code === 'UNKNOWN_PROVIDER') return 400
  if (err.code === 'AUTH_FAILED')      return 503
  return 502
}

export function createApp(
  paymentAdapters: Map<Provider, PaymentAdapter>,
  wifiAdapter: AfrimaxAdapter,
): express.Application {
  const app = express()
  app.use(express.json())

  app.post('/payment/initiate', async (req: Request, res: Response) => {
    const body = req.body as Partial<InitiateBody>
    if (!body.provider || body.amount_tambala == null || !body.phone_number || !body.reference) {
      res.status(400).json({ error: 'missing required fields' })
      return
    }
    try {
      const adapter = pickAdapter(body.provider, paymentAdapters)
      const result = await adapter.initiate({
        provider:      body.provider as Provider,
        amountTambala: BigInt(body.amount_tambala),
        phoneNumber:   body.phone_number,
        reference:     body.reference,
      })
      res.json({
        txn_id:         result.txnId,
        status:         result.status,
        provider:       result.provider,
        amount_tambala: Number(result.amountTambala),
      })
    } catch (err) {
      if (err instanceof AdapterError) {
        res.status(errorStatus(err)).json({ error: err.message, code: err.code })
      } else {
        res.status(500).json({ error: 'internal error' })
      }
    }
  })

  app.post('/payment/status', async (req: Request, res: Response) => {
    const body = req.body as Partial<StatusBody>
    if (!body.provider || !body.txn_id) {
      res.status(400).json({ error: 'missing required fields' })
      return
    }
    try {
      const adapter = pickAdapter(body.provider, paymentAdapters)
      const status = await adapter.status(body.txn_id)
      res.json({ status })
    } catch (err) {
      if (err instanceof AdapterError) {
        res.status(errorStatus(err)).json({ error: err.message, code: err.code })
      } else {
        res.status(500).json({ error: 'internal error' })
      }
    }
  })

  app.post('/wifi/session', async (req: Request, res: Response) => {
    const body = req.body as Partial<WifiSessionBody>
    if (!body.device_mac || body.duration_minutes == null) {
      res.status(400).json({ error: 'missing required fields' })
      return
    }
    try {
      const sessionReq: SessionRequest = {
        deviceMac:       body.device_mac,
        durationMinutes: body.duration_minutes,
      }
      const result = await wifiAdapter.startSession(sessionReq)
      res.json({ token: result.token, expires_at: result.expiresAt })
    } catch (err) {
      if (err instanceof AdapterError) {
        res.status(errorStatus(err)).json({ error: err.message, code: err.code })
      } else {
        res.status(500).json({ error: 'internal error' })
      }
    }
  })

  return app
}

// Entry point — only runs when this file is executed directly, not during tests.
const isMain = process.argv[1] === fileURLToPath(import.meta.url)
if (isMain) {
  const port = parseInt(process.env['SIDECAR_PORT'] ?? '3001', 10)

  const paymentAdapters: Map<Provider, PaymentAdapter> = new Map([
    [Provider.Airtel, new AirtelAdapter()],
    [Provider.Mpamba, new MpambaAdapter()],
  ])
  const wifiAdapter = new AfrimaxAdapter()

  const app = createApp(paymentAdapters, wifiAdapter)
  app.listen(port, () => {
    process.stdout.write(`ZAP sidecar listening on :${port}\n`)
  })
}
