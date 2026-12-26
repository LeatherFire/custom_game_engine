// Read once per setup or accepted hot reload. Quota and privacy settings
// may deny storage even when the browser supports WebGPU.
export function checkpoint(id, storage = () => globalThis.localStorage) {
  if (typeof id !== 'string' || !/^[a-z][a-z0-9-]{0,62}$/.test(id)) return undefined
  const key = 'luma.save.v1.' + id
  return {
    read() {
      try {
        const raw = storage().getItem(key)
        if (raw === null) return ''
        if (!raw || raw.length > 16384 || new TextEncoder().encode(raw).length > 16384) return 'invalid'
        return raw
      } catch { return undefined }
    },
    commit(text) {
      try {
        if (text === '') storage().removeItem(key)
        else storage().setItem(key, text)
        return 'ok'
      } catch { return 'error' }
    },
  }
}
