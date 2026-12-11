const all = selector => document.querySelectorAll(selector)
for (const button of all('[data-copy]')) {
  button.addEventListener('click', async () => {
    const source = document.getElementById(button.dataset.copy)
    const label = button.querySelector('span')
    const initial = label.textContent
    try {
      await navigator.clipboard.writeText(source.textContent.trim())
      label.textContent = 'Copiado. Pegalo en tu IA'
      button.disabled = true
      setTimeout(() => { label.textContent = initial; button.disabled = false }, 2700)
    } catch {
      source.closest('details')?.setAttribute('open','')
      const range = document.createRange()
      range.selectNodeContents(source)
      window.getSelection().removeAllRanges()
      window.getSelection().addRange(range)
      label.textContent = 'Copiá el texto seleccionado'
    }
  })
}
const search = document.querySelector('#search')
const normalize = s => s.toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g,'')
search?.addEventListener('input', () => {
  const terms = normalize(search.value).trim().split(/\s+/)
  let count = 0
  for (const row of all('.command')) {
    const haystack = normalize(row.textContent)
    row.hidden = !terms.every(t => haystack.includes(t))
    if (!row.hidden) count++
  }
  document.querySelector('#matches').textContent = count ? count + (count === 1 ? ' resultado' : ' resultados') : 'Sin coincidencias. Probá con stock, envío o precio.'
})
for (const button of all('[data-demo]')) {
  button.addEventListener('click', () => {
    for (const b of all('[data-demo]')) b.setAttribute('aria-pressed',String(b===button))
    for (const demo of all('.sample')) demo.hidden = demo.id !== button.dataset.demo
  })
}
if (document.querySelector('.sample')) {
  document.querySelector('[data-demo]').click()
  document.querySelector('.choices').hidden = false
}
