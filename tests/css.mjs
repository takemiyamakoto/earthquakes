// Lets Node import view modules that also pull in a stylesheet.
import { registerHooks } from 'node:module'
registerHooks({
  load(url, context, next) {
    return url.endsWith('.css') ? { format: 'module', source: '', shortCircuit: true } : next(url, context)
  },
})
