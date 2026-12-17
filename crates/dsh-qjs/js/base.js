// Worker-scope Web API layer for QuickJS, part 1 (no dependencies). Host primitives come from `__host` (Rust).
// Evaluated before vendor.js (URL, web streams) and web.js (Blob, Headers/Request/Response, fetch, ...).
(() => {
  const G = globalThis
  const H = G.__host
  const def = (name, value) => Object.defineProperty(G, name, { value, writable: true, configurable: true, enumerable: false })

  // QuickJS has no Intl. Support the harness's model badges and UTC time context.
  if (!G.Intl) def('Intl', {
    Segmenter: class {
      segment(input) { return H.graphemes(String(input)).map(segment => ({ segment })) }
    },
    Locale: class {
      constructor(locale) { this.language = locale.split('-')[0].toLowerCase() }
    },
    DateTimeFormat: class {
      constructor(locale, { timeZone = 'UTC' } = {}) {
        if (timeZone !== 'UTC' && timeZone !== 'Etc/UTC') throw new RangeError('Unsupported time zone: ' + timeZone)
      }
      resolvedOptions() { return { locale: 'en-US', timeZone: 'UTC' } }
      formatToParts(time = Date.now()) {
        const date = new Date(time)
        const [year, month, day, hour, minute, second] = date.toISOString().split(/[-T:.]/)
        const weekday = ['Sunday', 'Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday'][date.getUTCDay()]
        return Object.entries({ year, month, day, hour, minute, second, weekday, timeZoneName: 'GMT' })
          .map(([type, value]) => ({ type, value }))
      }
    },
  })

  // ---------- V8-shaped stacks: "Name: message\n    at f (file:line:col)". QuickJS leaves the first line out, and the
  // harness logger prints only `error.stack`, so every logged error lost its message.
  Error.prepareStackTrace = (e, sites) => {
    let head
    try { head = String(e) } catch { head = 'Error' }
    return head + sites.map(s => {
      const f = s.getFileName()
      return `\n    at ${s.getFunctionName() || '<anonymous>'} (${f == null ? 'native' : `${f}:${s.getLineNumber()}:${s.getColumnNumber()}`})`
    }).join('')
  }

  // ---------- console
  const fmt = (v, depth = 0) => {
    if (typeof v === 'string') return depth ? JSON.stringify(v) : v
    if (v instanceof Error) return `${v.stack || `${v.name}: ${v.message}`}${v.cause ? '\n[cause] ' + fmt(v.cause, 1) : ''}`
    if (typeof v === 'function') return `[Function ${v.name}]`
    if (typeof v !== 'object' || v === null) return String(v)
    if (depth > 2) return '[Object]'
    try {
      if (Array.isArray(v)) return '[' + v.slice(0, 20).map(x => fmt(x, depth + 1)).join(', ') + ']'
      return '{' + Object.keys(v).slice(0, 20).map(k => `${k}: ${fmt(v[k], depth + 1)}`).join(', ') + '}'
    } catch { return '[object]' }
  }
  const out = level => (...a) => H.print(level, a.map(x => fmt(x)).join(' '))
  def('console', { log: out('log'), info: out('info'), warn: out('warn'), error: out('error'), debug: out('debug'), trace: out('debug'), dir: out('log'), table: out('log'), group() {}, groupEnd() {}, time() {}, timeEnd() {}, assert(c, ...a) { if (!c) out('error')('Assertion failed', ...a) } })

  // ---------- timers (numeric handles; the Rust loop asks __timers.next() and calls __timers.fire())
  let nextTimer = 1
  const timers = new Map() // id -> { at, fn, args, every }
  const now = () => performance.now()
  def('setTimeout', (fn, ms = 0, ...args) => { const id = nextTimer++; timers.set(id, { at: now() + Math.max(0, +ms || 0), fn, args, every: 0 }); return id })
  def('setInterval', (fn, ms = 0, ...args) => { const id = nextTimer++; const every = Math.max(1, +ms || 0); timers.set(id, { at: now() + every, fn, args, every }); return id })
  def('clearTimeout', id => { timers.delete(+id) })
  def('clearInterval', id => { timers.delete(+id) })
  def('__timers', {
    next() { let min = Infinity; for (const t of timers.values()) if (t.at < min) min = t.at; return min === Infinity ? -1 : Math.max(0, min - now()) },
    fire() {
      const t0 = now()
      const due = [...timers].filter(([, t]) => t.at <= t0).sort((a, b) => a[1].at - b[1].at || a[0] - b[0])
      for (const [id, t] of due) {
        if (!timers.has(id)) continue
        if (t.every) t.at = t0 + t.every; else timers.delete(id)
        try { typeof t.fn === 'function' ? t.fn(...t.args) : (0, eval)(String(t.fn)) } catch (e) { console.error('timer callback threw:', e) }
        return true // one macrotask per call: the host drains microtasks between timers
      }
      return false
    },
  })

  // ---------- DOMException
  class DOMException extends Error {
    constructor(message = '', name = 'Error') { super(message); this.name = name }
    get code() { return { AbortError: 20, TimeoutError: 23, DataCloneError: 25, InvalidStateError: 11, NotSupportedError: 9 }[this.name] ?? 0 }
  }
  def('DOMException', DOMException)

  // ---------- Event / EventTarget
  const STOP = Symbol('stop'), STOPI = Symbol('stopImmediate')
  class Event {
    constructor(type, init = {}) {
      this.type = String(type); this.bubbles = !!init.bubbles; this.cancelable = !!init.cancelable; this.composed = !!init.composed
      this.defaultPrevented = false; this.timeStamp = now(); this.target = null; this.currentTarget = null; this.isTrusted = false; this.eventPhase = 0
    }
    preventDefault() { if (this.cancelable) this.defaultPrevented = true }
    stopPropagation() { this[STOP] = true }
    stopImmediatePropagation() { this[STOP] = true; this[STOPI] = true }
    composedPath() { return this.target ? [this.target] : [] }
  }
  class CustomEvent extends Event { constructor(type, init = {}) { super(type, init); this.detail = init.detail ?? null } }
  class MessageEvent extends Event {
    constructor(type, init = {}) { super(type, init); this.data = init.data; this.ports = init.ports ?? []; this.origin = init.origin ?? ''; this.lastEventId = ''; this.source = init.source ?? null }
  }
  class ErrorEvent extends Event { constructor(type, init = {}) { super(type, init); this.message = init.message ?? ''; this.error = init.error } }
  const LISTENERS = Symbol('listeners')
  class EventTarget {
    constructor() { Object.defineProperty(this, LISTENERS, { value: new Map() }) }
    addEventListener(type, fn, opts) {
      if (fn == null) return
      if (!this[LISTENERS]) Object.defineProperty(this, LISTENERS, { value: new Map() })
      const once = typeof opts === 'object' && !!opts?.once
      const signal = typeof opts === 'object' ? opts?.signal : undefined
      if (signal?.aborted) return
      let list = this[LISTENERS].get(type); if (!list) this[LISTENERS].set(type, list = [])
      if (list.some(l => l.fn === fn)) return
      const entry = { fn, once }
      list.push(entry)
      signal?.addEventListener('abort', () => this.removeEventListener(type, fn))
    }
    removeEventListener(type, fn) {
      const list = this[LISTENERS]?.get(type); if (!list) return
      const i = list.findIndex(l => l.fn === fn); if (i >= 0) list.splice(i, 1)
    }
    dispatchEvent(event) {
      try { Object.defineProperty(event, 'target', { value: this, configurable: true, writable: true }) } catch {}
      try { event.currentTarget = this } catch {}
      const handler = this['on' + event.type]
      const list = [...(this[LISTENERS]?.get(event.type) ?? [])]
      if (typeof handler === 'function' && !list.some(l => l.fn === handler)) list.unshift({ fn: handler })
      for (const l of list) {
        if (l.once) this.removeEventListener(event.type, l.fn)
        try { typeof l.fn === 'function' ? l.fn.call(this, event) : l.fn.handleEvent(event) } catch (e) { console.error(`listener for "${event.type}" threw:`, e) }
        if (event[STOPI]) break
      }
      return !event.defaultPrevented
    }
  }
  def('Event', Event); def('CustomEvent', CustomEvent); def('MessageEvent', MessageEvent); def('ErrorEvent', ErrorEvent); def('EventTarget', EventTarget)

  // ---------- AbortController / AbortSignal
  class AbortSignal extends EventTarget {
    constructor() { super(); this.aborted = false; this.reason = undefined; this.onabort = null }
    throwIfAborted() { if (this.aborted) throw this.reason }
    static abort(reason) { const c = new AbortController(); c.abort(reason); return c.signal }
    static timeout(ms) { const c = new AbortController(); setTimeout(() => c.abort(new DOMException('The operation timed out.', 'TimeoutError')), ms); return c.signal }
    static any(signals) {
      const c = new AbortController()
      for (const s of signals) { if (s.aborted) { c.abort(s.reason); return c.signal } }
      for (const s of signals) s.addEventListener('abort', () => c.abort(s.reason), { once: true })
      return c.signal
    }
  }
  const abortSignal = (signal, reason) => {
    if (signal.aborted) return
    signal.aborted = true
    signal.reason = reason === undefined ? new DOMException('This operation was aborted', 'AbortError') : reason
    signal.dispatchEvent(new Event('abort'))
  }
  class AbortController {
    constructor() { this.signal = new AbortSignal() }
    abort(reason) { abortSignal(this.signal, reason) }
  }
  def('AbortSignal', AbortSignal); def('AbortController', AbortController)

  // ---------- TextEncoder / TextDecoder (UTF-8; codec in Rust)
  class TextEncoder {
    get encoding() { return 'utf-8' }
    encode(s = '') { return new Uint8Array(H.utf8Encode(String(s))) }
    encodeInto(s, dest) { const b = this.encode(s); const n = Math.min(b.length, dest.length); dest.set(b.subarray(0, n)); return { read: s.length, written: n } }
  }
  const asBytes = (input) => {
    if (input === undefined || input === null) return new Uint8Array(0)
    if (input instanceof Uint8Array) return input
    if (ArrayBuffer.isView(input)) return new Uint8Array(input.buffer, input.byteOffset, input.byteLength)
    if (input instanceof ArrayBuffer || (typeof SharedArrayBuffer !== 'undefined' && input instanceof SharedArrayBuffer)) return new Uint8Array(input)
    throw new TypeError('TextDecoder.decode: argument is not a BufferSource')
  }
  class TextDecoder {
    constructor(label = 'utf-8', opts = {}) {
      const l = String(label).toLowerCase()
      if (l !== 'utf-8' && l !== 'utf8' && l !== 'unicode-1-1-utf-8') throw new RangeError(`TextDecoder: encoding ${label} not supported`)
      this.fatal = !!opts.fatal; this.ignoreBOM = !!opts.ignoreBOM; this.pending = new Uint8Array(0); this.bomSeen = false
    }
    get encoding() { return 'utf-8' }
    decode(input, opts = {}) {
      let bytes = asBytes(input)
      if (this.pending.length) { const m = new Uint8Array(this.pending.length + bytes.length); m.set(this.pending); m.set(bytes, this.pending.length); bytes = m; this.pending = new Uint8Array(0) }
      if (opts.stream) {
        // keep an incomplete trailing sequence for the next call
        let cut = bytes.length, i = bytes.length - 1, back = 0
        while (i >= 0 && back < 4 && (bytes[i] & 0xc0) === 0x80) { i--; back++ }
        if (i >= 0) { const b = bytes[i]; const need = b >= 0xf0 ? 4 : b >= 0xe0 ? 3 : b >= 0xc0 ? 2 : 1; if (need > back + 1) cut = i }
        this.pending = bytes.slice(cut); bytes = bytes.subarray(0, cut)
      }
      let s = bytes.length ? H.utf8Decode(bytes, this.fatal) : ''
      if (!this.ignoreBOM && !this.bomSeen && s.length) { if (s.charCodeAt(0) === 0xfeff) s = s.slice(1); this.bomSeen = true }
      if (!opts.stream) this.bomSeen = false
      return s
    }
  }
  def('TextEncoder', TextEncoder); def('TextDecoder', TextDecoder)

  // ---------- base64
  if (typeof G.atob !== 'function') {
    const A = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/'
    def('btoa', (s) => { s = String(s); let o = ''; for (let i = 0; i < s.length; i += 3) { const a = s.charCodeAt(i), b = s.charCodeAt(i + 1), c = s.charCodeAt(i + 2); if (a > 255 || b > 255 || c > 255) throw new DOMException('btoa: invalid character', 'InvalidCharacterError'); const n = (a << 16) | ((b || 0) << 8) | (c || 0); o += A[n >> 18 & 63] + A[n >> 12 & 63] + (i + 1 < s.length ? A[n >> 6 & 63] : '=') + (i + 2 < s.length ? A[n & 63] : '=') } return o })
    def('atob', (s) => { s = String(s).replace(/[\s=]/g, ''); let o = '', bits = 0, acc = 0; for (const ch of s) { const v = A.indexOf(ch); if (v < 0) throw new DOMException('atob: invalid character', 'InvalidCharacterError'); acc = (acc << 6) | v; bits += 6; if (bits >= 8) { bits -= 8; o += String.fromCharCode((acc >> bits) & 255) } } return o })
  }

  // ---------- crypto
  const getRandomValues = (arr) => { const b = new Uint8Array(H.random(arr.byteLength)); new Uint8Array(arr.buffer, arr.byteOffset, arr.byteLength).set(b); return arr }
  const hex = Array.from({ length: 256 }, (_, i) => i.toString(16).padStart(2, '0'))
  const randomUUID = () => { const b = getRandomValues(new Uint8Array(16)); b[6] = (b[6] & 0x0f) | 0x40; b[8] = (b[8] & 0x3f) | 0x80; const h = [...b].map(x => hex[x]); return `${h.slice(0, 4).join('')}-${h.slice(4, 6).join('')}-${h.slice(6, 8).join('')}-${h.slice(8, 10).join('')}-${h.slice(10).join('')}` }
  const subtle = {
    async digest(alg, data) { const name = typeof alg === 'string' ? alg : alg.name; return H.digest(String(name).toUpperCase(), asBytes(data)) },
  }
  for (const m of ['encrypt', 'decrypt', 'sign', 'verify', 'importKey', 'exportKey', 'generateKey', 'deriveKey', 'deriveBits', 'wrapKey', 'unwrapKey']) subtle[m] = async () => { throw new DOMException(`crypto.subtle.${m} is not implemented in the QuickJS host`, 'NotSupportedError') }
  def('crypto', { getRandomValues, randomUUID, subtle })

  // ---------- structuredClone (same-heap: transferables pass through by reference)
  const clone = (v, transfer, seen) => {
    if (typeof v !== 'object' || v === null) { if (typeof v === 'function' || typeof v === 'symbol') throw new DOMException('value could not be cloned', 'DataCloneError'); return v }
    if (seen.has(v)) return seen.get(v)
    if (transfer.includes(v)) return v
    const tag = Object.prototype.toString.call(v)
    let r
    if (v instanceof ArrayBuffer) r = v.slice(0)
    else if (ArrayBuffer.isView(v)) { r = v instanceof DataView ? new DataView(v.buffer.slice(v.byteOffset, v.byteOffset + v.byteLength)) : new v.constructor(v) }
    else if (v instanceof Date) r = new Date(v.getTime())
    else if (v instanceof RegExp) r = new RegExp(v.source, v.flags)
    else if (v instanceof Map) { r = new Map(); seen.set(v, r); for (const [k, x] of v) r.set(clone(k, transfer, seen), clone(x, transfer, seen)); return r }
    else if (v instanceof Set) { r = new Set(); seen.set(v, r); for (const x of v) r.add(clone(x, transfer, seen)); return r }
    else if (v instanceof Error) { r = new (G[v.name] ?? Error)(v.message); r.name = v.name; if (v.stack) r.stack = v.stack; if ('cause' in v) r.cause = clone(v.cause, transfer, seen) }
    else if (G.Blob && v instanceof G.Blob) r = v
    else if (G.MessagePort && v instanceof G.MessagePort) throw new DOMException('MessagePort must be transferred', 'DataCloneError')
    else if (G.ReadableStream && v instanceof G.ReadableStream) throw new DOMException('ReadableStream must be transferred', 'DataCloneError')
    else if (Array.isArray(v)) { r = new Array(v.length); seen.set(v, r); for (let i = 0; i < v.length; i++) r[i] = clone(v[i], transfer, seen); return r }
    else if (tag === '[object Object]' || tag === '[object Arguments]') { r = {}; seen.set(v, r); for (const k of Object.keys(v)) r[k] = clone(v[k], transfer, seen); return r }
    else if (v instanceof Boolean || v instanceof Number || v instanceof String) r = Object(v.valueOf())
    else throw new DOMException(`${tag} could not be cloned`, 'DataCloneError')
    seen.set(v, r)
    return r
  }
  def('structuredClone', (v, opts) => clone(v, opts?.transfer ?? [], new Map()))

  // ---------- MessageChannel / MessagePort (in-heap; delivery is a macrotask)
  class MessagePort extends EventTarget {
    constructor() { super(); this._other = null; this._queue = []; this._started = false; this._closed = false; this._onmessage = null }
    get onmessage() { return this._onmessage }
    set onmessage(fn) { this._onmessage = fn; this.start() }
    start() { if (this._started) return; this._started = true; this._flush() }
    close() { this._closed = true; if (this._other) this._other._closed = true }
    postMessage(data, transfer) {
      const list = Array.isArray(transfer) ? transfer : transfer?.transfer ?? []
      const target = this._other; if (!target || this._closed) return
      const ports = list.filter(x => x instanceof MessagePort)
      const cloned = structuredClone(data, { transfer: list })
      target._queue.push(new MessageEvent('message', { data: cloned, ports }))
      target._flush()
    }
    _flush() {
      if (!this._started || this._scheduled) return
      this._scheduled = true
      setTimeout(() => {
        this._scheduled = false
        while (this._queue.length && !this._closed) this.dispatchEvent(this._queue.shift())
      }, 0)
    }
    dispatchEvent(e) { return super.dispatchEvent.call(this, e) }
  }
  class MessageChannel { constructor() { this.port1 = new MessagePort(); this.port2 = new MessagePort(); this.port1._other = this.port2; this.port2._other = this.port1 } }
  def('MessagePort', MessagePort); def('MessageChannel', MessageChannel)

  // ---------- worker global scope: `self` is an EventTarget; the page side is G.__page (driver's "worker" handle)
  const scope = new EventTarget()
  const page = new EventTarget()
  def('self', G)
  def('name', 'dsh-host') // this name turns the engine's VFS mirror on (it then talks to js/idb.js)
  def('addEventListener', scope.addEventListener.bind(scope))
  def('removeEventListener', scope.removeEventListener.bind(scope))
  def('dispatchEvent', scope.dispatchEvent.bind(scope))
  const deliver = (target, data, transfer) => {
    const list = Array.isArray(transfer) ? transfer : transfer?.transfer ?? []
    const ports = list.filter(x => x instanceof MessagePort)
    const cloned = structuredClone(data, { transfer: list })
    setTimeout(() => target.dispatchEvent(new MessageEvent('message', { data: cloned, ports })), 0)
  }
  def('postMessage', (data, transfer) => deliver(page, data, transfer))
  def('close', () => { G.__closed = true })
  def('__page', { postMessage: (data, transfer) => deliver(scope, data, transfer), addEventListener: page.addEventListener.bind(page), removeEventListener: page.removeEventListener.bind(page) })
  def('navigator', { userAgent: 'dsh-qjs-spike (QuickJS-ng)', hardwareConcurrency: 1, language: 'en-US', languages: ['en-US'], platform: 'Win32', onLine: true })
  def('Worker', class Worker { constructor() { throw new Error('Worker: sub-workers are not available in the QuickJS host (shell disabled)') } })
})()
