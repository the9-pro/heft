// IndexedDB shaped exactly as big as the engine's VFS persistence uses it: open/upgrade, one object store,
// readonly cursor over everything, put/delete(key | IDBKeyRange.bound) in readwrite transactions, oncomplete/onerror.
// Data lives in the Rust host (src/store.rs); a transaction's writes go there as one batch when it completes.
(() => {
  const G = globalThis
  const H = G.__host
  const def = (name, value) => Object.defineProperty(G, name, { value, writable: true, configurable: true, enumerable: false })
  const later = fn => setTimeout(fn, 0)

  class IDBKeyRange {
    constructor(lower, upper, lowerOpen, upperOpen) { this.lower = lower; this.upper = upper; this.lowerOpen = lowerOpen; this.upperOpen = upperOpen }
    static bound(lower, upper, lowerOpen = false, upperOpen = false) { return new IDBKeyRange(String(lower), String(upper), lowerOpen, upperOpen) }
  }
  def('IDBKeyRange', IDBKeyRange)

  class Req { constructor(source, transaction) { this.result = undefined; this.error = null; this.source = source; this.transaction = transaction; this.readyState = 'pending'; this.onsuccess = null; this.onerror = null } }
  const fire = (target, type, extra = {}) => { const ev = { type, target, ...extra }; target['on' + type]?.(ev) }

  class Store {
    constructor(tx, name) { this.transaction = tx; this.name = name }
    put(value, key) {
      this.transaction._need('readwrite')
      const k = String(key)
      if (value && value.bytes instanceof Uint8Array) this.transaction._ops.push({ op: 'put', key: k, mode: value.mode ?? 0o644, mtime: value.mtime ?? 0, bytes: value.bytes.slice() })
      else if (value && value.removed === true) this.transaction._ops.push({ op: 'tomb', key: k })
      else throw new DOMException('dsh-qjs idb: only { bytes, mode, mtime } and { removed: true } values are supported', 'DataError')
      return this.transaction._req(this, k)
    }
    delete(key) {
      this.transaction._need('readwrite')
      if (key instanceof IDBKeyRange) this.transaction._ops.push({ op: 'delRange', lo: key.lower, hi: key.upper })
      else this.transaction._ops.push({ op: 'del', key: String(key) })
      return this.transaction._req(this, undefined)
    }
    openCursor() {
      const tx = this.transaction
      const req = new Req(this, tx)
      tx._pending++
      later(() => {
        const { meta, bytes } = H.idbLoad()
        const all = new Uint8Array(bytes)
        const rows = JSON.parse(meta) // [key, mode, mtime, removed, off, len]
        let i = 0
        const step = () => {
          if (i >= rows.length) { req.result = null; req.readyState = 'done'; fire(req, 'success'); tx._settle(); return }
          const [key, mode, mtime, removed, off, len] = rows[i++]
          let advanced = false
          req.result = {
            key,
            value: removed ? { removed: true } : { bytes: all.slice(off, off + len), mode, mtime },
            continue() { if (advanced) throw new DOMException('cursor already advanced', 'InvalidStateError'); advanced = true; Promise.resolve().then(step) },
          }
          fire(req, 'success')
          if (!advanced) tx._settle() // iteration stopped early
        }
        step()
      })
      return req
    }
  }

  class Tx {
    constructor(db, names, mode) {
      this.db = db; this.mode = mode; this.error = null; this.oncomplete = null; this.onerror = null; this.onabort = null
      this._ops = []; this._pending = 0; this._done = false
      this._names = Array.isArray(names) ? names : [names]
      later(() => this._settle(true))
    }
    objectStore(name) { if (!this._names.includes(name)) throw new DOMException(`no store ${name} in this transaction`, 'NotFoundError'); return new Store(this, name) }
    _need(mode) { if (this.mode !== mode) throw new DOMException('transaction is readonly', 'ReadOnlyError') }
    _req(source, result) { const r = new Req(source, this); later(() => { r.result = result; r.readyState = 'done'; fire(r, 'success') }); return r }
    _settle(initial = false) {
      if (!initial) this._pending--
      if (this._pending > 0 || this._done) return
      later(() => {
        if (this._pending > 0 || this._done) return
        this._done = true
        if (this._ops.length) {
          let size = 0
          for (const o of this._ops) if (o.bytes) size += o.bytes.byteLength
          const blob = new Uint8Array(size); let at = 0
          const ops = this._ops.map(o => { if (!o.bytes) return o; blob.set(o.bytes, at); const r = { op: o.op, key: o.key, mode: o.mode, mtime: o.mtime, off: at, len: o.bytes.byteLength }; at += o.bytes.byteLength; return r })
          const err = H.idbCommit(JSON.stringify(ops), blob)
          if (err) { this.error = new DOMException(err, 'UnknownError'); fire(this, 'error'); fire(this, 'abort'); return }
        }
        fire(this, 'complete')
      })
    }
  }

  class DB {
    constructor(name, version) { this.name = name; this.version = version }
    createObjectStore(name) { return { name } }
    transaction(names, mode = 'readonly') { return new Tx(this, names, mode) }
    close() {}
  }

  def('indexedDB', {
    open(name, version = 1) {
      const req = new Req(null, null)
      later(() => {
        if (name !== 'the9pro-engine-vfs') { req.error = new DOMException(`dsh-qjs idb: only the the9pro-engine-vfs database is backed (${name})`, 'NotFoundError'); fire(req, 'error'); return }
        const db = new DB(name, version)
        req.result = db
        req.onupgradeneeded?.({ type: 'upgradeneeded', target: req, oldVersion: 0, newVersion: version })
        req.readyState = 'done'
        fire(req, 'success')
      })
      return req
    },
    deleteDatabase(name) { const req = new Req(null, null); later(() => fire(req, 'success')); return req },
  })
})()
