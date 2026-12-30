// Refit the archived Network forecast on expanding prefixes. Its routines
// are private, so append a driver to a disposable copy in the ignored cache.
// No evaluation catalog, scores or outcome dates enter the temporary tree.
import { createHash } from 'node:crypto'
import { execFileSync } from 'node:child_process'
import {
  copyFileSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  renameSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from 'node:fs'
import { join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const repo = fileURLToPath(new URL('../', import.meta.url))
const src = join(repo, 'research/footprint')
const cache = resolve('.cache/footprint')
const sha = (bytes) => createHash('sha256').update(bytes).digest('hex')
const lock = JSON.parse(readFileSync(join(src, 'network/network-lock.json')))
const maps = readFileSync(join(src, 'network/network.bin'))
const width = 73336 * 4
if (sha(maps) !== lock.mapsSha256 || maps.length !== width * 6) throw new Error('Network forecast changed')
const setup = join(cache, 'frontier-setup')
mkdirSync(setup, { recursive: true })
const dir = mkdtempSync(join(setup, 'build-'))
try {
  const crate = join(dir, 'research/footprint')
  const data = join(dir, '.cache/footprint')
  for (const d of [join(crate, 'src'), data, join(dir, '.deps')]) mkdirSync(d, { recursive: true })
  for (const name of ['Cargo.toml', 'Cargo.lock']) copyFileSync(join(src, name), join(crate, name))
  for (const name of [
    'model',
    'research/atlas',
    'research/outlook',
    'research/patches',
    'research/Cargo.toml',
  ]) {
    symlinkSync(join(repo, name), join(dir, name))
  }
  symlinkSync(resolve('.deps/makoto'), join(dir, '.deps/makoto'))
  for (const name of ['trust', 'direct', 'history.csv', 'geometry.csv'])
    symlinkSync(join(cache, name), join(data, name))
  for (const [name, digest] of Object.entries(lock.sourceSha256)) {
    let text = readFileSync(join(src, 'src', name), 'utf8')
    if (sha(text) !== digest) throw new Error('Network source changed: ' + name)
    if (name === 'network.rs')
      text += '\n' + readFileSync(join(src, 'src/bin/frontier/prepare.inc.rs'), 'utf8')
    if (name === 'main.rs') {
      const entry = 'Some("network") =>'
      if (!text.includes(entry)) throw new Error('Missing Network entry point')
      text = text.replace(
        entry,
        'Some("prefixes") => return discovery::direct::trust::network::prepare_frontier(&grid, &inputs),\n        ' +
          entry,
      )
    }
    writeFileSync(join(crate, 'src', name), text)
  }
  execFileSync(
    'cargo',
    ['run', '--offline', '--release', '--locked', '--bin', 'footprint', '--', 'prefixes'],
    {
      cwd: crate,
      env: { ...process.env, CARGO_TARGET_DIR: join(setup, 'target') },
      stdio: 'inherit',
    },
  )
  const folder = 'frontier-v1'
  const final = readFileSync(join(data, folder, '2024.bin'))
  const expected = Buffer.concat([4, 3, 1].map((k) => maps.subarray(k * width, (k + 1) * width)))
  if (!final.equals(expected)) throw new Error('Network refit differs from the archived 2024 maps')
  mkdirSync(join(cache, folder), { recursive: true })
  for (let issue = 2004; issue <= 2024; issue += 2) {
    const name = join(folder, issue + '.bin')
    renameSync(join(data, name), join(cache, name))
  }
  console.log('All three final Network maps reproduce the archived forecast byte for byte.')
} finally {
  rmSync(dir, { recursive: true, force: true })
}
