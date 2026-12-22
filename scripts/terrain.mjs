// Rebuild the globe's elevation data with Node >= 22.2. See public/earth/README.md.
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFile, writeFile } from 'node:fs/promises'
import { crc32, deflateSync } from 'node:zlib'

// Sample the center of each 5 × 5 block in the one-arcminute ice surface grid.
const url = 'https://oceanwatch.pifsc.noaa.gov/erddap/griddap/ETOPO_2022_v1_60s.dods?z%5B2:5:10797%5D%5B2:5:21597%5D'
async function download() {
  const response = await fetch(url)
  if (!response.ok) throw new Error(`NOAA returned HTTP ${response.status}`)
  return Buffer.from(await response.arrayBuffer())
}

const data = process.argv[2] ? await readFile(process.argv[2]) : await download()
assert.equal(createHash('sha256').update(data).digest('hex'),
  'bf9a1987c69e19963e6347604320268c58a1baa54f261c07dd02bb35cfae6565',
  'ETOPO response changed. Check the grid definition and values before updating.')

// DAP2 binary grid. Two copies of the element count precede the Float32 array.
// Rows run south to north. Longitudes increase eastward from Greenwich.
const cols = 4320
const rows = 2160
const offset = data.indexOf('Data:\n') + 6 + 8
assert.equal(data.readUInt32BE(offset - 4), cols * rows)
const sample = (x, y) => data.readFloatBE(offset + 4 * (y * cols + x % cols))
const lerp = (a, b, t) => a + (b - a) * t

const width = 4096
const height = 2048
const scanlines = Buffer.alloc((width + 1) * height)
for (let y = 0; y < height; y++) {
  const v = rows - (y + 0.5) * rows / height - 0.5
  const j = Math.floor(v)
  const row = y * (width + 1)
  scanlines[row] = 1 // PNG Sub filter, delta against the preceding byte
  let previous = 0
  for (let x = 0; x < width; x++) {
    const u = cols / 2 + (x + 0.5) * cols / width - 0.5
    const i = Math.floor(u)
    const z = lerp(
      lerp(sample(i, j), sample(i + 1, j), u - i),
      lerp(sample(i, j + 1), sample(i + 1, j + 1), u - i),
      v - j,
    )
    // Keep shallow negative values below sea level after quantization.
    const value = Math.min(z < 0 ? 127 : 255, Math.max(0, 128 + Math.round(z / 80)))
    scanlines[row + x + 1] = value - previous
    previous = value
  }
}

function chunk(type, payload) {
  const out = Buffer.alloc(payload.length + 12)
  out.writeUInt32BE(payload.length)
  out.write(type, 4)
  payload.copy(out, 8)
  out.writeUInt32BE(crc32(out.subarray(4, -4)), out.length - 4)
  return out
}

const header = Buffer.alloc(13)
header.writeUInt32BE(width)
header.writeUInt32BE(height, 4)
header[8] = 8 // 8-bit grayscale, no gamma or color profile
const png = Buffer.concat([
  Buffer.from('89504e470d0a1a0a', 'hex'),
  chunk('IHDR', header),
  chunk('IDAT', deflateSync(scanlines, { level: 9 })),
  chunk('IEND', Buffer.alloc(0)),
])
await writeFile(new URL('../public/earth/elevation.png', import.meta.url), png)
console.log(`Wrote ${width} × ${height} elevation grid (${png.length} bytes).`)
