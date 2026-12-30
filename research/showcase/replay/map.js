"use strict"
// A paired local projection. Pixel positions are identical across the two maps.
function linkedMaps(report) {
  const surfaces = ["before", "after"].map((id) => document.getElementById(id))
  const show = document.getElementById("show")
  const W = surfaces[0].width,
    H = surfaces[0].height
  const radius = 6371,
    rad = Math.PI / 180,
    km = 1960 / W
  const canvas = document.createElement("canvas"),
    g = canvas.getContext("2d")
  const image = new Image()
  let heights,
    frame,
    selected,
    points = []
  image.onload = () => {
    canvas.width = image.width
    canvas.height = image.height
    g.drawImage(image, 0, 0)
    heights = g.getImageData(0, 0, image.width, image.height).data
    canvas.width = W
    canvas.height = H
    if (frame) render(frame)
  }
  image.src = ATLAS.terrain
  function project(a, b) {
    const u = Math.sin(rad * a),
      v = Math.cos(rad * a),
      lon = rad * b
    function forward(row) {
      const lat = row[1] * rad,
        d = row[2] * rad - lon
      const y = Math.sin(lat),
        c = Math.cos(lat)
      const arc = Math.acos(Math.min(1, u * y + v * c * Math.cos(d)))
      const k = ((arc < 1e-9 ? 1 : arc / Math.sin(arc)) * radius) / km
      return { x: W / 2 + k * c * Math.sin(d), y: H / 2 - k * (v * y - u * c * Math.cos(d)), row }
    }
    function inverse(x, y) {
      const r = Math.hypot(x, y),
        t = (r * km) / radius,
        z = Math.cos(t)
      const w = r ? Math.sin(t) / r : 0
      return [Math.asin(u * z + v * y * w), lon + Math.atan2(x * w, v * z - u * y * w)]
    }
    return { forward, inverse }
  }
  function height([lat, lon]) {
    const w = image.width,
      h = image.height
    const x = w * (lon / (2 * Math.PI) + 1.5) - 0.5
    const y = Math.max(0, Math.min(h - 1.001, h * (0.5 - lat / Math.PI) - 0.5))
    const i = Math.floor(x),
      j = Math.floor(y)
    const f = x - i
    const at = (row) =>
      (1 - f) * heights[4 * (row * w + (i % w))] + f * heights[4 * (row * w + ((i + 1) % w))]
    return (at(j) * (1 - y + j) + at(j + 1) * (y - j) - 128) * 80
  }
  function relief(map) {
    if (!heights) return
    const field = new Float32Array(W * H)
    for (let j = 0; j < H; ++j)
      for (let i = 0; i < W; ++i) field[j * W + i] = height(map.inverse(i - W / 2, H / 2 - j))
    const data = g.createImageData(W, H)
    for (let j = 0; j < H; ++j)
      for (let i = 0; i < W; ++i) {
        const k = j * W + i,
          z = field[k],
          land = z >= -30
        const left = i > 0 ? field[k - 1] : z,
          top = j > 0 ? field[k - W] : z
        const shadow = Math.tanh((2 * z - left - top) / 500)
        const hill = Math.min(1, Math.max(0, z / 4600))
        const shelf = Math.max(0, 1 + z / 5800)
        const edge = land && (left < -30 || top < -30) ? 38 : 0
        const col = land
          ? [46 + hill * 77, 83 + hill * 57, 83 + hill * 43]
          : [8 + shelf * 14, 28 + shelf * 27, 50 + shelf * 19]
        for (let c = 0; c < 3; c++) data.data[4 * k + c] = col[c] + shadow * (land ? 35 : 22) + edge
        data.data[4 * k + 3] = 255
      }
    g.putImageData(data, 0, 0)
    g.strokeStyle = "#b8dbe216"
    g.lineWidth = 1
    for (let y = -1000; y <= 1000; y += 500) {
      g.beginPath()
      g.moveTo(W / 2 + y / km, 0)
      g.lineTo(W / 2 + y / km, H)
      g.moveTo(0, H / 2 + y / km)
      g.lineTo(W, H / 2 + y / km)
      g.stroke()
    }
    const fade = g.createLinearGradient(0, H - 64, 0, H)
    fade.addColorStop(0, "#03142000")
    fade.addColorStop(1, "#031420b0")
    g.fillStyle = fade
    g.fillRect(0, H - 64, W, 64)
    g.fillStyle = "#d2e4e8"
    g.font = "15px ui-monospace,monospace"
    g.fillRect(24, H - 25, 200 / km, 2)
    g.fillRect(24, H - 30, 2, 7)
    g.fillRect(24 + 200 / km, H - 30, 2, 7)
    g.fillText("200 km", 116, H - 19)
    g.fillText("N ↑", W - 58, H - 19)
  }
  const prob = (mu) => -Math.expm1(-mu * frame.q)
  function paint() {
    if (!selected || !heights) return
    for (const [m, el] of surfaces.entries()) {
      const ctx = el.getContext("2d")
      ctx.drawImage(canvas, 0, 0)
      for (const { row, x, y } of points) {
        const p = prob(row[4 + m])
        const t = Math.max(0, Math.min(1, (Math.log10(p) + 5) / 4))
        const size = 1.65 + 6.35 * t * t + Math.max(0, Math.log10(p / 0.1)) * 1.6
        ctx.fillStyle = t > 0.78 ? "#ff6848" : t > 0.34 ? "#ff9a50" : "#ffd99b"
        ctx.globalAlpha = Math.max(
          0.06,
          Math.min(0.95, 0.15 + 0.95 * t + 0.1 * Math.log10(p / 1e-5)),
        )
        ctx.beginPath()
        ctx.arc(x, y, size, 0, Math.PI * 2)
        ctx.fill()
      }
      ctx.globalAlpha = 1
      if (show.checked)
        for (const { row, x, y } of points) {
          if (!row[3]) continue
          ctx.beginPath()
          ctx.arc(x, y, 10.8, 0, Math.PI * 2)
          ctx.strokeStyle = "#062128"
          ctx.lineWidth = 4.5
          ctx.stroke()
          ctx.strokeStyle = "#65ffc3"
          ctx.lineWidth = 2.7
          ctx.stroke()
        }
      const { x, y } = selected
      ctx.save()
      ctx.translate(x, y)
      ctx.beginPath()
      ctx.arc(0, 0, 14.5, 0, 2 * Math.PI)
      ctx.strokeStyle = "#081722"
      ctx.lineWidth = 6
      ctx.stroke()
      ctx.strokeStyle = "white"
      ctx.lineWidth = 2.8
      ctx.stroke()
      for (let i = 0; i < 4; ++i) {
        ctx.beginPath()
        ctx.moveTo(15, 0)
        ctx.lineTo(27, 0)
        ctx.strokeStyle = "#061822b0"
        ctx.lineWidth = 5
        ctx.stroke()
        ctx.strokeStyle = "#f7ffff"
        ctx.lineWidth = 2
        ctx.stroke()
        ctx.rotate(Math.PI / 2)
      }
      ctx.restore()
      el.setAttribute(
        "aria-label",
        document.getElementById(m ? "newName" : "baseName").textContent +
          ", cell " +
          selected.row[0] +
          ", " +
          (100 * prob(selected.row[4 + m])).toPrecision(4) +
          " percent",
      )
    }
  }
  function choose(p) {
    if (!p) return
    selected = p
    paint()
    report(frame, p.row)
  }
  function center() {
    choose(points.find((p) => p.row[0] === frame.focus))
  }
  function render(f) {
    const last = frame === f ? selected?.row[0] : f.focus
    frame = f
    const row = f.cells.find((c) => c[0] === f.focus)
    const map = project(row[1], row[2])
    points = f.cells.map(map.forward).filter((p) => p.x >= 0 && p.y >= 0 && p.x <= W && p.y <= H)
    relief(map)
    choose(points.find((p) => p.row[0] === last))
  }
  function closest(x, y, dx, dy) {
    let nearest,
      best = Infinity
    for (const p of points) {
      const a = p.x - x,
        b = p.y - y
      if ((dx || dy) && a * dx + b * dy < 9) continue
      const d = a * a + b * b + 2 * (dx * b - dy * a) ** 2
      if (d < best) {
        best = d
        nearest = p
      }
    }
    if (nearest && nearest !== selected) choose(nearest)
  }
  for (const el of surfaces) {
    function locate(e) {
      const r = el.getBoundingClientRect()
      closest((W * (e.clientX - r.x)) / r.width, (H * (e.clientY - r.y)) / r.height, 0, 0)
    }
    el.addEventListener("pointermove", (e) => {
      if (e.pointerType === "mouse") locate(e)
    })
    el.addEventListener("click", locate)
    el.addEventListener("keydown", (e) => {
      const d = { ArrowUp: [0, -1], ArrowDown: [0, 1], ArrowLeft: [-1, 0], ArrowRight: [1, 0] }[
        e.key
      ]
      if (e.key === "Escape") center()
      if (d) {
        e.preventDefault()
        closest(selected.x, selected.y, ...d)
      }
    })
  }
  show.addEventListener("change", () => choose(selected))
  document.getElementById("center").addEventListener("click", center)
  return render
}
