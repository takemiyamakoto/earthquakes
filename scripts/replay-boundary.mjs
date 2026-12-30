// Use the release code layout that reproduced every archived map on Apple
// Silicon. The frozen scorer still checks all hashes before accepting results.
import { spawnSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'

if (!process.env.BOUNDARY_BIN) {
  const build = spawnSync('cargo', [
    'rustc', '--release', '--locked', '--manifest-path', 'research/boundary/Cargo.toml',
    '--message-format=json-render-diagnostics', '--', '-C', 'codegen-units=64'
  ], {
    cwd: fileURLToPath(new URL('../', import.meta.url)),
    encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit']
  })
  if (build.error) throw build.error
  if (build.status !== 0) throw new Error('Boundary build failed with ' + (build.signal ?? build.status))
  const binary = build.stdout.trim().split('\n').map(line => JSON.parse(line)).find(
    msg => msg.reason === 'compiler-artifact' && msg.target.name === 'boundary' && msg.executable
  )
  if (!binary) throw new Error('Cargo did not report a boundary executable')
  process.env.BOUNDARY_BIN = binary.executable
}
await import('./score-boundary.mjs')
