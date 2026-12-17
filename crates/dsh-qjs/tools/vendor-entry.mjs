// DEV-TIME bundle entry: pure-JS URL (whatwg-url) and WHATWG streams (web-streams-polyfill) for QuickJS.
// Built by tools/build-vendor.sh, which installs the pinned versions next to a copy of this file.
import { URL, URLSearchParams } from 'whatwg-url'
import * as WS from 'web-streams-polyfill/dist/ponyfill.es2018.mjs'
const def = (k, v) => Object.defineProperty(globalThis, k, { value: v, writable: true, configurable: true })
def('URL', URL); def('URLSearchParams', URLSearchParams)
for (const k of ['ReadableStream', 'ReadableStreamDefaultReader', 'ReadableStreamBYOBReader', 'ReadableStreamDefaultController', 'ReadableByteStreamController', 'ReadableStreamBYOBRequest', 'WritableStream', 'WritableStreamDefaultWriter', 'WritableStreamDefaultController', 'TransformStream', 'TransformStreamDefaultController', 'ByteLengthQueuingStrategy', 'CountQueuingStrategy']) if (WS[k]) def(k, WS[k])
