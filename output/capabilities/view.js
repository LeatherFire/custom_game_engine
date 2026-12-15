// Çift tıklayarak açılabilmesi için veriler yerel, klasik bir betikten gelir.
const { cases, groups, rows, labels, frames, product } = globalThis.lumaParity
const $ = selector => document.querySelector(selector)
const byId = new Map(rows.map(row => [row.id, row]))
let current = cases[0]
let statusFilter = ''
const node = (tag, text, className) => {
  const el = document.createElement(tag)
  if (text) el.textContent = text
  if (className) el.className = className
  return el
}
function link(text, href) {
  const a = node('a', text)
  a.href = href
  return a
}
const fold = text => text.toLocaleLowerCase('tr').normalize('NFD').replace(/\p{M}/gu, '').replaceAll('ı', 'i')
const index = new Map(rows.map(row => [row.id, fold([row.id, row.title, row.ts, ...row.mac, ...row.web, ...row.three, row.test].join(' '))]))
const slider = $('#frame input')
function divide() {
  $('#frame').style.setProperty('--split', slider.value + '%')
  slider.setAttribute('aria-valuetext', 'Metal yüzde ' + slider.value + ', WebGPU yüzde ' + (100 - slider.value))
}
slider.oninput = divide
divide()
const scene = $('#scene')
for (const f of frames) scene.add(new Option(f.name, f.scene))
function showFrame() {
  const f = frames.find(f => f.scene === scene.value)
  for (const target of ['metal', 'web']) {
    const image = $('#' + target)
    image.src = f.scene + '-' + target + '.png'
    image.alt = f.name + ' · Luma ' + (target === 'metal' ? 'Metal' : 'WebGPU')
  }
  $('#diff').textContent = 'RGB farkı ' + f.mae.toFixed(4).replace('.', ',') + ' / 255'
  $('#source').replaceChildren('Luma · 1920 × 1080 · ', link('Mac ↗', $('#metal').src), '  ', link('Web ↗', $('#web').src))
}
scene.onchange = showFrame
$('#revision').textContent = product.revision

for (const [i, item] of cases.entries()) {
  const button = node('button')
  button.append(node('small', '0' + (i+1)), node('span', item.title), node('small', String(item.ids.length)))
  button.onclick = () => switchCase(item)
  $('#modes').append(button)
}
function switchCase(item) {
  current = item
  $('#note').textContent = item.note
  scene.value = item.scene
  showFrame()
  Array.from($('#modes').children).forEach((button, i) => button.setAttribute('aria-pressed', cases[i] === item))
  clear()
}
const filters = Object.entries({ '': 'Tümü', ...labels }).map(([key, name]) => {
  const button = node('button', name, key)
  const total = node('span')
  button.append(total)
  button.onclick = () => { statusFilter = key; render() }
  $('#filters').append(button)
  return { key, button, total }
})
function clear() {
  $('#query').value = ''
  statusFilter = ''
  render()
}
$('#clear').onclick = clear
$('#query').oninput = render

function entry(row) {
  const details = node('details')
  const summary = node('summary', null, row.scope)
  const task = node('span', null, 'task')
  task.append(node('small', row.id), node('strong', row.title))
  summary.append(task, node('span', labels[row.scope], 'status'), node('span', row.three[0], 'reference'))
  const content = node('div', null, 'content')
  for (const [title, [text, path]] of [['Mac · Metal', row.mac], ['Web · WebGPU', row.web]]) {
    const evidence = node('div')
    evidence.append(node('h3', title), node('p', text), link('Kanıtı aç ↗', '../../' + path))
    content.append(evidence)
  }
  const next = node('div')
  next.append(node('h3', 'Önerilen deney'), node('p', row.test), link('Three.js belgesi ↗', row.three[1]))
  content.append(next)
  if (['P06', 'P07', 'P08'].includes(row.id)) {
    const result = node('div', null, 'probe')
    result.append(link('Three.js deneyi ↗', 'product.json'), ' · ' + product.pixel.join(', ') +
      ' pikselinde ' + product.hit + ' seçildi. Kaputun kopyalanan boyası #' + product.selected_after +
      ' oldu. Kapıda #' + product.control_after + ' korundu. Yalnız model verisi sınandı.')
    content.append(result)
  }
  if (row.ts) {
    const code = node('pre')
    code.append(node('code', row.ts))
    content.append(code)
  }
  details.append(summary, content)
  return details
}
function render() {
  const terms = fold($('#query').value.trim()).split(/\s+/)
  const found = current.ids.filter(id => terms.every(term => index.get(id).includes(term)))
  for (const { key, button, total } of filters) {
    button.setAttribute('aria-pressed', key === statusFilter)
    total.textContent = found.filter(id => !key || byId.get(id).scope === key).length
  }
  const selected = new Set(found.filter(id => !statusFilter || byId.get(id).scope === statusFilter))
  $('#empty').hidden = selected.size !== 0
  const container = $('#results')
  container.replaceChildren()
  for (const group of current.key === 'all' ? groups : [current]) {
    const visible = group.ids.filter(id => selected.has(id))
    if (!visible.length) continue
    if (group.name) container.append(node('h2', group.name))
    for (const id of visible) container.append(entry(byId.get(id)))
  }
}
switchCase(current)
