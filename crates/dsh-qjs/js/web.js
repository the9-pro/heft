// Worker-scope Web API layer for QuickJS, part 3: Blob/File/FormData, Headers/Request/Response, fetch (host-routed),
// DecompressionStream (gunzip in Rust), TextDecoderStream/TextEncoderStream, location. Needs base.js + vendor.js.
(() => {
  const G = globalThis
  const H = G.__host
  const def = (name, value) => Object.defineProperty(G, name, { value, writable: true, configurable: true, enumerable: false })
  const enc = new TextEncoder()
  const toBytes = (x) => {
    if (x instanceof Uint8Array) return x
    if (ArrayBuffer.isView(x)) return new Uint8Array(x.buffer, x.byteOffset, x.byteLength)
    if (x instanceof ArrayBuffer) return new Uint8Array(x)
    return enc.encode(String(x))
  }
  const concat = (chunks) => {
    let n = 0; for (const c of chunks) n += c.byteLength
    const out = new Uint8Array(n); let o = 0
    for (const c of chunks) { out.set(c, o); o += c.byteLength }
    return out
  }

  class Blob {
    constructor(parts = [], opts = {}) {
      this._bytes = concat(parts.map(p => p instanceof Blob ? p._bytes : toBytes(p)))
      this.type = String(opts.type ?? '').toLowerCase()
    }
    get size() { return this._bytes.byteLength }
    async arrayBuffer() { return this._bytes.slice().buffer }
    async bytes() { return this._bytes.slice() }
    async text() { return new TextDecoder().decode(this._bytes) }
    slice(start, end, type) { const b = new Blob([], { type }); b._bytes = this._bytes.slice(start, end); return b }
    stream() { const bytes = this._bytes; return new ReadableStream({ start(c) { if (bytes.byteLength) c.enqueue(bytes.slice()); c.close() } }) }
  }
  class File extends Blob { constructor(parts, name, opts = {}) { super(parts, opts); this.name = String(name); this.lastModified = opts.lastModified ?? Date.now() } }
  class FormData {
    constructor() { this._e = [] }
    _v(v, name) { return v instanceof Blob ? (name !== undefined || !(v instanceof File) ? new File([v], name ?? 'blob', { type: v.type }) : v) : String(v) }
    append(k, v, name) { this._e.push([String(k), this._v(v, name)]) } set(k, v, name) { this.delete(k); this.append(k, v, name) }
    get(k) { return this._e.find(e => e[0] === k)?.[1] ?? null } getAll(k) { return this._e.filter(e => e[0] === k).map(e => e[1]) }
    has(k) { return this._e.some(e => e[0] === k) } delete(k) { this._e = this._e.filter(e => e[0] !== k) }
    *entries() { yield* this._e } [Symbol.iterator]() { return this.entries() }
  }
  def('Blob', Blob); def('File', File); def('FormData', FormData)

  class Headers {
    constructor(init) {
      this._m = new Map()
      if (init instanceof Headers) for (const [k, v] of init) this.append(k, v)
      else if (Array.isArray(init) || (init && typeof init[Symbol.iterator] === 'function')) for (const [k, v] of init) this.append(k, v)
      else if (init) for (const k of Object.keys(init)) this.append(k, init[k])
    }
    append(k, v) { k = String(k).toLowerCase(); v = String(v).trim(); const p = this._m.get(k); this._m.set(k, p === undefined ? v : `${p}, ${v}`) }
    set(k, v) { this._m.set(String(k).toLowerCase(), String(v).trim()) }
    get(k) { return this._m.get(String(k).toLowerCase()) ?? null }
    has(k) { return this._m.has(String(k).toLowerCase()) }
    delete(k) { this._m.delete(String(k).toLowerCase()) }
    getSetCookie() { const v = this.get('set-cookie'); return v === null ? [] : [v] }
    forEach(fn, self) { for (const [k, v] of this) fn.call(self, v, k, this) }
    *entries() { yield* [...this._m].sort((a, b) => a[0] < b[0] ? -1 : a[0] > b[0] ? 1 : 0) }
    *keys() { for (const [k] of this.entries()) yield k }
    *values() { for (const [, v] of this.entries()) yield v }
    [Symbol.iterator]() { return this.entries() }
  }
  def('Headers', Headers)

  // Body mixin: source is null | Uint8Array | ReadableStream
  const extract = (body) => {
    if (body === undefined || body === null) return { source: null, type: null }
    if (typeof body === 'string') return { source: enc.encode(body), type: 'text/plain;charset=UTF-8' }
    if (body instanceof URLSearchParams) return { source: enc.encode(body.toString()), type: 'application/x-www-form-urlencoded;charset=UTF-8' }
    if (body instanceof Blob) return { source: body._bytes, type: body.type || null }
    if (body instanceof ReadableStream) return { source: body, type: null }
    if (body instanceof ArrayBuffer || ArrayBuffer.isView(body)) return { source: toBytes(body).slice(), type: null }
    if (body instanceof FormData) {
      const boundary = '----dshqjs' + crypto.randomUUID().replace(/-/g, '')
      const esc = s => String(s).replace(/"/g, '%22').replace(/\r?\n/g, ' ')
      const parts = []
      for (const [k, v] of body._e) {
        if (v instanceof File) parts.push(enc.encode(`--${boundary}\r\nContent-Disposition: form-data; name="${esc(k)}"; filename="${esc(v.name)}"\r\nContent-Type: ${v.type || 'application/octet-stream'}\r\n\r\n`), v._bytes, enc.encode('\r\n'))
        else parts.push(enc.encode(`--${boundary}\r\nContent-Disposition: form-data; name="${esc(k)}"\r\n\r\n${v}\r\n`))
      }
      parts.push(enc.encode(`--${boundary}--\r\n`))
      return { source: concat(parts), type: `multipart/form-data; boundary=${boundary}` }
    }
    return { source: enc.encode(String(body)), type: 'text/plain;charset=UTF-8' }
  }
  const readAll = async (stream) => {
    const reader = stream.getReader(); const chunks = []
    for (;;) { const { value, done } = await reader.read(); if (done) break; chunks.push(toBytes(value)) }
    return concat(chunks)
  }
  class Body {
    _initBody(body, headers) {
      const { source, type } = extract(body)
      this._source = source; this._stream = null; this.bodyUsed = false
      if (type && !headers.has('content-type')) headers.set('content-type', type)
    }
    get body() {
      if (this._source === null) return null
      if (this._stream === null) {
        if (this._source instanceof ReadableStream) this._stream = this._source
        else { const bytes = this._source; this._stream = new ReadableStream({ start(c) { if (bytes.byteLength) c.enqueue(bytes); c.close() } }) }
      }
      return this._stream
    }
    async _consume() {
      if (this.bodyUsed) throw new TypeError('Body has already been consumed')
      this.bodyUsed = true
      if (this._source === null) return new Uint8Array(0)
      if (this._stream === null && this._source instanceof Uint8Array) return this._source
      return readAll(this.body)
    }
    async arrayBuffer() { const b = await this._consume(); return b.slice().buffer }
    async bytes() { return (await this._consume()).slice() }
    async text() { return new TextDecoder().decode(await this._consume()) }
    async json() { return JSON.parse(await this.text()) }
    async blob() { return new Blob([await this._consume()], { type: this.headers.get('content-type') ?? '' }) }
    async formData() { throw new TypeError('formData() not supported in the QuickJS host') }
    _cloneSource() {
      if (this._source instanceof ReadableStream || this._stream !== null) { const [a, b] = this.body.tee(); this._source = a; this._stream = a; return b }
      return this._source
    }
  }
  class Request extends Body {
    constructor(input, init = {}) {
      super()
      const from = input instanceof Request ? input : null
      this.url = from ? from.url : new URL(String(input), G.location?.href).href
      this.method = String(init.method ?? from?.method ?? 'GET').toUpperCase()
      this.headers = new Headers(init.headers ?? from?.headers)
      this.signal = init.signal ?? from?.signal ?? new AbortController().signal
      this.redirect = init.redirect ?? 'follow'; this.credentials = init.credentials ?? 'same-origin'; this.mode = init.mode ?? 'cors'
      this.cache = init.cache ?? 'default'; this.keepalive = !!init.keepalive; this.duplex = init.duplex; this.referrer = 'about:client'; this.integrity = ''
      this._initBody(init.body !== undefined ? init.body : from ? from._cloneSource() : null, this.headers)
    }
    clone() { return new Request(this, { body: this._cloneSource() }) }
  }
  const STATUS = { 200: 'OK', 201: 'Created', 204: 'No Content', 400: 'Bad Request', 401: 'Unauthorized', 403: 'Forbidden', 404: 'Not Found', 500: 'Internal Server Error' }
  class Response extends Body {
    constructor(body = null, init = {}) {
      super()
      this.status = init.status ?? 200; this.statusText = init.statusText ?? STATUS[this.status] ?? ''
      this.headers = new Headers(init.headers); this.type = 'default'; this.url = init.url ?? ''; this.redirected = false
      this._initBody(body, this.headers)
    }
    get ok() { return this.status >= 200 && this.status < 300 }
    clone() { return new Response(this._cloneSource(), { status: this.status, statusText: this.statusText, headers: this.headers, url: this.url }) }
    static json(data, init = {}) { const h = new Headers(init.headers); if (!h.has('content-type')) h.set('content-type', 'application/json'); return new Response(JSON.stringify(data), { ...init, headers: h }) }
    static error() { const r = new Response(null, { status: 0 }); r.type = 'error'; return r }
    static redirect(url, status = 302) { return new Response(null, { status, headers: { location: String(url) } }) }
  }
  def('Request', Request); def('Response', Response)

  // blob: URLs (the persist layer hands its hydration overlay to the worker this way)
  const blobs = new Map(); let blobN = 0
  URL.createObjectURL = (blob) => { const u = `blob:http://localhost/${++blobN}`; blobs.set(u, blob); return u }
  URL.revokeObjectURL = (u) => { blobs.delete(String(u)) }

  // fetch: host-file:<name> (a file compiled into the app), blob:, else the Rust HTTP client.
  const nets = new Map(); let netN = 0
  def('__net', {
    head(id, status, statusText, headersJson, url) {
      const n = nets.get(id); if (!n) return
      n.headed = true
      const nullBody = status === 101 || status === 204 || status === 205 || status === 304
      n.resolve(new Response(nullBody ? null : n.stream, { status, statusText, headers: JSON.parse(headersJson), url }))
    },
    chunk(id, buf) { const n = nets.get(id); if (n && !n.done) n.ctl.enqueue(new Uint8Array(buf)) },
    end(id) { const n = nets.get(id); if (!n) return; nets.delete(id); n.cleanup(); if (!n.done) { n.done = true; try { n.ctl.close() } catch {} } },
    error(id, message) {
      const n = nets.get(id); if (!n) return; nets.delete(id); n.cleanup()
      const e = new TypeError(`fetch failed: ${message}`)
      if (!n.headed) n.reject(e); else if (!n.done) { n.done = true; n.ctl.error(e) }
    },
  })
  def('fetch', async (input, init = {}) => {
    const req = input instanceof Request && Object.keys(init).length === 0 ? input : new Request(input, init)
    if (req.signal.aborted) throw req.signal.reason
    const url = req.url
    if (url.startsWith('host-file:')) {
      const bytes = new Uint8Array(H.readFile(decodeURIComponent(url.slice('host-file:'.length))))
      const CHUNK = 256 * 1024; let at = 0
      return new Response(new ReadableStream({ pull(c) { if (at >= bytes.length) c.close(); else { c.enqueue(bytes.subarray(at, at + CHUNK)); at += CHUNK } } }), { url })
    }
    if (url.startsWith('blob:')) {
      const b = blobs.get(url); if (!b) throw new TypeError(`fetch: unknown blob URL ${url}`)
      return new Response(b, { url })
    }
    const body = req._source === null ? null : await req.bytes()
    const id = ++netN
    return await new Promise((resolve, reject) => {
      const n = { headed: false, done: false, resolve, reject, ctl: null, cleanup: () => {} }
      n.stream = new ReadableStream({ start(c) { n.ctl = c }, cancel() { if (nets.get(id) === n) { nets.delete(id); n.cleanup(); n.done = true; H.fetchAbort(id) } } })
      const onAbort = () => {
        if (nets.get(id) !== n) return
        nets.delete(id); n.cleanup(); H.fetchAbort(id)
        const r = req.signal.reason ?? new DOMException('This operation was aborted', 'AbortError')
        if (!n.headed) reject(r); else if (!n.done) { n.done = true; n.ctl.error(r) }
      }
      req.signal.addEventListener('abort', onAbort)
      n.cleanup = () => req.signal.removeEventListener('abort', onAbort)
      nets.set(id, n)
      const raw = body === null ? null : body.buffer.slice(body.byteOffset, body.byteOffset + body.byteLength)
      const refused = H.fetchStart(id, req.method, url, JSON.stringify([...req.headers]), raw, req.redirect)
      if (refused) { nets.delete(id); n.cleanup(); reject(new TypeError(`fetch: ${refused} (${req.method} ${url})`)) }
    })
  })

  // createImageBitmap / OffscreenCanvas: what the engine's sharp shim needs (decode, scaled drawImage, convertToBlob).
  class ImageBitmap {
    constructor(id, width, height) { this._id = id; this.width = width; this.height = height }
    close() { if (this._id) { H.imgFree(this._id); this._id = 0 } }
  }
  def('ImageBitmap', ImageBitmap)
  def('createImageBitmap', async (src) => {
    const bytes = src instanceof Blob ? src._bytes : toBytes(src)
    const [id, w, h] = JSON.parse(H.imgDecode(bytes))
    return new ImageBitmap(id, w, h)
  })
  class OffscreenCanvas {
    constructor(width, height) { this.width = width; this.height = height; this._draw = null }
    getContext(kind) {
      if (kind !== '2d') return null
      const canvas = this
      return { canvas, imageSmoothingQuality: 'low', imageSmoothingEnabled: true, drawImage(bmp) { canvas._draw = bmp._id } }
    }
    async convertToBlob(o = {}) {
      const r = H.imgRender(this._draw ?? 0, this.width, this.height, String(o.type ?? 'image/png'), Number(o.quality ?? 0.92))
      return new Blob([new Uint8Array(r.bytes)], { type: r.type })
    }
  }
  def('OffscreenCanvas', OffscreenCanvas)

  class DecompressionStream {
    constructor(format) {
      if (!['gzip', 'deflate', 'deflate-raw'].includes(format)) throw new TypeError(`DecompressionStream: unsupported format ${format}`)
      const chunks = []
      const t = new TransformStream({
        transform(chunk) { chunks.push(toBytes(chunk).slice()) },
        flush(c) { c.enqueue(new Uint8Array(H.inflate(format, concat(chunks)))) },
      })
      this.readable = t.readable; this.writable = t.writable
    }
  }
  class CompressionStream {
    constructor(format) {
      if (!['gzip', 'deflate', 'deflate-raw'].includes(format)) throw new TypeError(`CompressionStream: unsupported format ${format}`)
      const chunks = []
      const t = new TransformStream({ transform(chunk) { chunks.push(toBytes(chunk).slice()) }, flush(c) { c.enqueue(new Uint8Array(H.deflate(format, concat(chunks)))) } })
      this.readable = t.readable; this.writable = t.writable
    }
  }
  class TextDecoderStream {
    constructor(label, opts) { const d = new TextDecoder(label, opts); const t = new TransformStream({ transform(c, ctl) { const s = d.decode(c, { stream: true }); if (s) ctl.enqueue(s) }, flush(ctl) { const s = d.decode(); if (s) ctl.enqueue(s) } }); this.readable = t.readable; this.writable = t.writable; this.encoding = 'utf-8' }
  }
  def('DecompressionStream', DecompressionStream); def('CompressionStream', CompressionStream)
  def('TextDecoderStream', TextDecoderStream)
  def('location', Object.freeze({ href: 'http://localhost/worker.js', origin: 'http://localhost', protocol: 'http:', host: 'localhost', hostname: 'localhost', port: '', pathname: '/worker.js', search: '', hash: '', toString() { return this.href } }))
})()
