// Page side of the dsh worker inside the same QuickJS heap — what the engine's browser client does in a page
// page: tunnel frames (/api RPC + streams), VFS port, AppServer port (tools implemented in Rust), $events client
// (approvals are rejected), session/follow → normalized events (events.ts), turns matched by requestId (runTurn).
// Rust drives it through __api.call(cid, name, argsJson, bytes) and gets answers via __host.reply / __host.event.
(() => {
  const H = globalThis.__host
  const worker = globalThis.__page
  const enc = new TextEncoder()
  const dec = new TextDecoder()
  const now = () => performance.now()
  const log = (s) => H.print('log', s)
  let nextId = 1
  const unary = new Map()
  const streams = new Map()

  worker.addEventListener('message', ({ data: f }) => {
    if (f.t === 'res') {
      const p = unary.get(f.id); unary.delete(f.id)
      p?.resolve({ status: f.status, text: f.body ? dec.decode(new Uint8Array(f.body)) : (f.message ?? '') })
    } else if (f.t === 'res-head') {
      const p = unary.get(f.id); if (p) { p.status = f.status; p.chunks = [] }
    } else if (f.t === 'res-chunk') {
      unary.get(f.id)?.chunks.push(dec.decode(new Uint8Array(f.chunk), { stream: true }))
    } else if (f.t === 'res-end' || f.t === 'res-err') {
      const p = unary.get(f.id); unary.delete(f.id)
      p?.resolve({ status: p.status, text: p.chunks.join('') + (f.message ?? '') })
    } else if (f.t === 'stream-item') {
      streams.get(f.id)?.item(f.value)
    } else if (f.t === 'stream-end' || f.t === 'stream-error') {
      streams.get(f.id)?.end(f)
    } else {
      log(`[page] unexpected frame ${JSON.stringify(f).slice(0, 200)}`)
    }
  })

  const request = (method, url, bodyText) => new Promise((resolve, reject) => {
    const id = nextId++
    unary.set(id, { resolve, reject })
    const frame = { t: 'req', id, method, url: 'http://localhost' + url, headers: { 'content-type': 'application/json' } }
    if (bodyText !== undefined) frame.body = enc.encode(bodyText).buffer
    worker.postMessage(frame)
  })
  async function rpc(method, args) {
    const r = await request('POST', '/api/' + method, JSON.stringify({ type: 'client-request', rpcId: crypto.randomUUID(), method, payload: { args } }))
    let body
    try { body = JSON.parse(r.text) } catch { throw new Error(`rpc ${method}: HTTP ${r.status}: ${r.text.slice(0, 300)}`) }
    if (body?.result?.ok !== true) throw new Error(`rpc ${method}: ${JSON.stringify(body?.result?.error ?? body).slice(0, 500)}`)
    return body.result.value
  }
  /** Async queue over a tunnel stream. */
  function open(endpoint, payload) {
    const id = nextId++
    const items = []; let waiting = null; let ended = null
    streams.set(id, {
      item(v) { if (waiting) { const w = waiting; waiting = null; w({ value: v, done: false }) } else items.push(v) },
      end(f) { streams.delete(id); ended = f; if (waiting) { const w = waiting; waiting = null; w({ value: undefined, done: true }) } },
    })
    worker.postMessage({ t: 'stream-open', id, endpoint, payload })
    return {
      next: () => items.length ? Promise.resolve({ value: items.shift(), done: false }) : ended ? Promise.resolve({ value: undefined, done: true }) : new Promise(r => { waiting = r }),
      close() { if (!ended) { worker.postMessage({ t: 'abort', id }); streams.delete(id); ended = { t: 'closed' }; if (waiting) { const w = waiting; waiting = null; w({ done: true }) } } },
      get ended() { return ended },
    }
  }

  // ---- VFS port
  const vfs = new MessageChannel()
  const vfsWaiters = new Map()
  vfs.port1.onmessage = ({ data }) => { if (data.t === 'res') { const w = vfsWaiters.get(data.id); vfsWaiters.delete(data.id); w?.(data) } }
  const vfsReq = (op, extra = {}) => new Promise((resolve, reject) => {
    const id = nextId++
    vfsWaiters.set(id, d => d.ok ? resolve(d.value) : reject(new Error(d.error)))
    vfs.port1.postMessage({ id, op, ...extra })
  })
  worker.postMessage({ t: 'fork-vfs-port' }, [vfs.port2])
  const flush = () => vfsReq('flush')

  // ---- AppServer port: tools are Rust closures; calls go out through __host.toolCall and come back via __api.toolDone
  const app = new MessageChannel()
  const toolWaits = new Map()
  const server = JSON.parse(H.appServer) // { name, instructions, tools: [{ name, description, inputSchema, readOnly }] }
  app.port1.onmessage = async ({ data: m }) => {
    if (m.id === undefined) return // notifications: a cancelled call's tool thread keeps running, its result is dropped
    const reply = (body) => app.port1.postMessage({ jsonrpc: '2.0', id: m.id, ...body })
    if (m.method === 'initialize') reply({ result: { protocolVersion: m.params?.protocolVersion ?? '2025-06-18', serverInfo: { name: server.name, version: '1' }, capabilities: { tools: {} }, ...server.instructions ? { instructions: server.instructions } : {} } })
    else if (m.method === 'tools/list') reply({ result: { tools: server.tools.map(t => ({ name: t.name, description: t.description, inputSchema: t.inputSchema, annotations: { readOnlyHint: !!t.readOnly } })) } })
    else if (m.method === 'tools/call') {
      const result = await new Promise(r => { toolWaits.set(m.id, r); H.toolCall(m.id, String(m.params?.name), JSON.stringify(m.params?.arguments ?? {})) })
      reply({ result })
    } else reply({ error: { code: -32601, message: `Method not found: ${m.method}` } })
  }
  worker.postMessage({ t: 'fork-app-port' }, [app.port2])

  // ---- $events: the app's tools only read, so every sandbox approval the engine asks for is rejected
  async function answerEvents() {
    for (;;) {
      const s = open('$events', { args: {} })
      let clientId
      for (let r = await s.next(); !r.done; r = await s.next()) {
        const f = r.value
        if (f.type === 'ready') clientId = f.clientId
        if (f.type !== 'waterfall') continue
        void (async () => {
          let outcome = { kind: 'next' }
          if (f.event === 'approval/request') {
            H.print('warn', `[page] approval request for ${f.request?.toolName} rejected`)
            outcome = { kind: 'result', value: 'rejected' }
          }
          await rpc('$events/result', { clientId, eventId: f.eventId, outcome })
        })().catch(e => H.print('warn', `[page] $events answer failed: ${e}`))
      }
      await new Promise(r => setTimeout(r, 1000))
    }
  }

  // ---- events.ts normalizer (raw events reduced to their type name)
  const textOf = (parts, type = 'text') => (parts ?? []).filter(p => p?.type === type).map(p => String(p.text ?? '')).join('')
  const parseArgs = (raw) => { if (typeof raw !== 'string') return raw ?? null; try { return JSON.parse(raw) } catch { return raw } }
  const usageOf = (u) => u == null ? undefined : { input: Number(u.inputTokens ?? 0), output: Number(u.outputTokens ?? 0), cacheRead: u.cacheReadTokens ?? null, reasoning: u.reasoningTokens ?? null, total: u.totalTokens ?? Number(u.inputTokens ?? 0) + Number(u.outputTokens ?? 0) }
  function createNormalizer() {
    const names = new Map()
    return (frame) => {
      if (frame.type === 'assistant-stream') {
        const c = frame.frame.type === 'chunk' ? frame.frame.chunk : undefined
        if (c?.type === 'text-delta') return [{ type: 'text-delta', text: String(c.text) }]
        if (c?.type === 'reasoning-delta') return [{ type: 'reasoning-delta', text: String(c.text) }]
        return []
      }
      if (frame.type !== 'event') return []
      const { type, data } = frame.event
      switch (type) {
        case 'turn/start': return [{ type: 'turn-start' }]
        case 'step/start': return [{ type: 'step-start' }]
        case 'user/message': return data?.source?.kind === 'user' ? [{ type: 'user', text: textOf(data.content) }] : [{ type: 'raw', name: type }]
        case 'assistant/message': {
          const content = data?.message?.content
          const reasoning = textOf(content, 'reasoning')
          return [{ type: 'assistant', text: textOf(content), reasoning: reasoning || null, toolCalls: (content ?? []).filter(p => p?.type === 'tool-call').map(p => ({ id: String(p.id), name: String(p.name), args: parseArgs(p.arguments) })), usage: usageOf(data?.usage) ?? null }]
        }
        case 'tool/call': names.set(String(data.callId), String(data.name)); return [{ type: 'tool-call', id: String(data.callId), name: String(data.name), args: parseArgs(data.arguments) }]
        case 'tool/result': {
          const m = data?.message
          const id = String(m?.toolCallId ?? m?.source?.callId)
          return [{ type: 'tool-result', id, name: names.get(id) ?? '', output: textOf(m?.content), isError: m?.isError === true }]
        }
        case 'compaction/start': return [{ type: 'compaction', phase: 'start' }]
        case 'compaction/end': return [{ type: 'compaction', phase: data?.error == null ? 'end' : 'failed' }]
        case 'turn/end': return [{ type: 'turn-end', reason: String(data?.reason?.kind), error: data?.reason?.error?.message ?? null }]
        default: return [{ type: 'raw', name: type }]
      }
    }
  }
  /** session/follow with seq de-duplication (the tunnel is lossless postMessage; no reopen logic needed here). */
  function follow(sessionId) {
    const s = open('session/follow', { args: { request: { address: { kind: 'session', sessionId }, assistantStream: true } } })
    let lastSeq
    return {
      async next() {
        for (;;) {
          const r = await s.next()
          if (r.done) return r
          const f = r.value
          if (f.type === 'snapshot') { if (lastSeq === undefined) { lastSeq = f.cursor; return { value: f, done: false } } for (const rec of f.records) if (rec.event.seq > lastSeq) { lastSeq = rec.event.seq; return { value: { type: 'event', event: rec.event }, done: false } } continue }
          if (f.type === 'event') { if (lastSeq !== undefined && f.event.seq <= lastSeq) continue; lastSeq = f.event.seq }
          return { value: f, done: false }
        }
      },
      close: () => s.close(),
    }
  }

  /** One turn (engine.ts runTurn without the per-session serialization: a prompt sent while a turn runs is queued
   *  by the harness itself, and this function follows until the turn that consumed *its* requestId ends). */
  async function ask(sessionId, content, streamId) {
    const frames = follow(sessionId)
    try {
      const opened = await frames.next()
      if (opened.done) throw new Error('session/follow did not open')
      const requestId = crypto.randomUUID()
      const t0 = now()
      await rpc('session/prompt', { request: { requestId, sessionId, mode: 'queue', content } })
      const normalize = createNormalizer()
      let current, ours
      const started = new Set(), foreign = new Set()
      let pending = []
      const emit = (e) => H.event(streamId, JSON.stringify({ ...e, t: Math.round(now() - t0) }))
      for (let r = await frames.next(); !r.done; r = await frames.next()) {
        const f = r.value
        if (f.type === 'event') {
          const { type, data } = f.event
          if (type === 'turn/start') { current = data.turn; started.add(data.turn); pending = [] }
          if (type === 'user/message' && data?.source?.kind === 'user' && current !== undefined) {
            if (data.source.rpcId !== requestId) { if (ours === undefined) foreign.add(current) }
            else if (ours === undefined) { ours = current; for (const e of pending) emit(e); pending = [] }
          }
        }
        for (const e of normalize(f)) {
          if (current !== undefined && current === ours) emit(e)
          else if (current !== undefined) pending.push(e)
        }
        if (f.type === 'event' && f.event.type === 'turn/end') {
          const { turn, reason } = f.event.data
          if (turn === ours || (ours === undefined && started.has(turn) && !foreign.has(turn))) {
            if (turn !== ours) for (const e of pending) emit(e)
            await flush().catch(() => {})
            return { reason: String(reason?.kind), error: reason?.error?.message ?? null, turn, ms: Math.round(now() - t0) }
          }
        }
      }
      throw new Error('session/follow closed before the turn ended')
    } finally { frames.close() }
  }

  async function history(sessionId) {
    const frames = follow(sessionId)
    let snap
    try { const r = await frames.next(); if (r.done || r.value.type !== 'snapshot') throw new Error('session/follow did not open'); snap = r.value } finally { frames.close() }
    let records = snap.records.map(r => r.event)
    for (let more = snap.hasMore; more && records.length > 0;) {
      const page = await rpc('session/page', { request: { address: { kind: 'session', sessionId }, throughSeq: snap.cursor, beforeSeq: records[0]?.seq } })
      const oldest = records[0]?.seq ?? Infinity
      const older = page.records.map(r => r.event).filter(e => e.seq < oldest)
      if (!older.length) break
      records = [...older, ...records]; more = page.hasMore === true
    }
    const normalize = createNormalizer()
    return records.flatMap(event => normalize({ type: 'event', event })).filter(e => e.type !== 'raw')
  }

  const workspaces = new Map()
  const workspaceOf = (path) => { let id = workspaces.get(path); if (!id) { id = rpc('workspace/create', { request: { path } }).then(v => String(v.workspace.workspaceId)); workspaces.set(path, id) } return id }
  const content = (a) => [{ type: 'text', text: a.text }]

  const commands = {
    async rpc(a) { const v = await rpc(a.method, a.args ?? {}); await flush(); return v ?? null },
    flush,
    async createSession(a) {
      const cwd = a.cwd ?? '/dsh/workspace'
      const workspaceId = await workspaceOf(cwd).catch(() => undefined)
      const { sessionId } = await rpc('session/create', { request: { agentPreset: a.preset ?? 'app', ...workspaceId === undefined ? { cwd } : { workspaceId } } })
      if (a.model) await rpc('session/selectModel', { request: { sessionId, ...a.model } })
      await flush()
      return sessionId
    },
    async listSessions() {
      // contextPressure: the token meter's occupancy (the upstream UI's context meter), compaction included.
      return (await rpc('session/list', { _request: {} })).items.map(i => {
        const v = i.projections?.values, p = v?.contextPressure
        return { id: String(i.sessionId), title: typeof v?.title === 'string' ? v.title : null, updatedAt: i.updatedAt ?? null, contextTokens: p?.projectedTokens ?? p?.pressureTokens ?? null }
      })
    },
    ask: (a, _b, cid) => ask(a.sessionId, content(a), cid),
    async steer(a) { await rpc('session/prompt', { request: { requestId: crypto.randomUUID(), sessionId: a.sessionId, mode: 'steer', content: content(a) } }); return null },
    async cancel(a) { await rpc('session/cancel', { request: { sessionId: a.sessionId } }); return null },
    history: (a) => history(a.sessionId),
    async fsWrite(a, bytes) { await vfsReq('write', { path: a.path, data: new Uint8Array(bytes) }); return null },
    fsList: async (a) => (await vfsReq('list', { prefix: a.prefix })).map(f => f.path),
    async fsRemove(a) { await vfsReq('remove', { path: a.path }); return null },
  }

  globalThis.__api = {
    call(cid, name, argsJson, bytes) {
      const f = commands[name]
      if (!f) { H.reply(cid, false, JSON.stringify(`unknown command ${name}`)); return }
      Promise.resolve().then(() => f(JSON.parse(argsJson), bytes, cid)).then(
        v => H.reply(cid, true, JSON.stringify(v ?? null)),
        e => H.reply(cid, false, JSON.stringify(String(e?.message ?? e))),
      )
    },
    toolDone(callId, ok, text) { const w = toolWaits.get(callId); toolWaits.delete(callId); w?.(ok ? { content: [{ type: 'text', text }] } : { content: [{ type: 'text', text }], isError: true }) },
  }

  // ---- boot
  worker.postMessage({ t: 'init', image: 'host-file:image', overlays: JSON.parse(H.overlays) })
  ;(async () => {
    const boot = await request('GET', '/__boot__')
    if (boot.status !== 200) throw new Error(`boot payload HTTP ${boot.status}: ${boot.text.slice(0, 500)}`)
    await vfsReq('status')
    void answerEvents()
    H.ready(true, '')
  })().catch(e => H.ready(false, String(e?.stack || e)))
})()
