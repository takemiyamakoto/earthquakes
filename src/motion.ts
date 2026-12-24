// Small helpers for movement. All of them stand still for readers who prefer less.
export const calm = typeof matchMedia === 'function' ? matchMedia('(prefers-reduced-motion: reduce)') : { matches: true }

const running = new WeakMap<Element, { frame: number; value: number }>()
/** Roll a number toward its next value. */
export function roll(el: HTMLElement, to: number, write: (value: number) => string, time = 700) {
  const old = running.get(el)
  if (old) cancelAnimationFrame(old.frame)
  const from = old?.value ?? 0
  const state = { frame: 0, value: from }
  running.set(el, state)
  if (calm.matches || from === to) {
    state.value = to
    el.textContent = write(to)
    return
  }
  const start = performance.now()
  const step = (now: number) => {
    const t = Math.min(1, Math.max(0, (now - start) / time))
    state.value = t === 1 ? to : from + (to - from) * (1 - (1 - t) ** 4)
    el.textContent = write(state.value)
    if (t < 1) state.frame = requestAnimationFrame(step)
  }
  state.frame = requestAnimationFrame(step)
}
/** Mark elements as they scroll into sight, so that CSS can bring them in. */
export function appear(root: HTMLElement, selector: string) {
  if (calm.matches || typeof IntersectionObserver !== 'function') return
  const seen = new IntersectionObserver(
    (entries) => {
      for (const { isIntersecting, target } of entries) {
        if (!isIntersecting) continue
        target.classList.replace('unseen-yet', 'seen')
        seen.unobserve(target)
      }
    },
    { root, rootMargin: '0px 0px -8% 0px' },
  )
  for (const el of root.querySelectorAll(selector)) {
    el.classList.add('unseen-yet')
    seen.observe(el)
  }
}
/** Show one link at a time. It moves on by itself unless someone is reading. */
export function cycle(host: HTMLElement, time = 7000) {
  const links = [...host.querySelectorAll<HTMLElement>('a')]
  const dots = document.createElement('div')
  dots.className = 'dots'
  let at = 0
  const show = (i: number) => {
    at = i
    links.forEach((a, k) => (a.hidden = k !== i))
    ;[...dots.children].forEach((d, k) => d.setAttribute('aria-pressed', String(k === i)))
  }
  links.forEach((a, i) => {
    const dot = document.createElement('button')
    dot.setAttribute('aria-label', a.textContent!.trim())
    dot.onclick = () => show(i)
    dots.append(dot)
  })
  host.append(dots)
  show(0)
  setInterval(() => {
    if (!calm.matches && !document.hidden && !host.matches(':hover, :focus-within')) show((at + 1) % links.length)
  }, time)
}
