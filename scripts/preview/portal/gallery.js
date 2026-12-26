const controls=document.querySelectorAll('nav button')
const warning=document.querySelector('#warning')
function language(lang) {
  const tr=lang==='tr'
  document.documentElement.lang=lang
  document.title=tr?'Luma Engine • Oyunlar':'Luma Engine • Games'
  for (const button of controls) button.setAttribute('aria-pressed',String(button.lang===lang))
  warning.hidden=false
  if (location.protocol==='file:') {
    warning.textContent=tr?'Paket klasöründe Play Web.command dosyasını aç veya node start.mjs çalıştır.':
      'Open Play Web.command or run node start.mjs in the preview folder.'
  } else if (!navigator.gpu || !isSecureContext) {
    warning.textContent=tr?'WebGPU bulunamadı. WebGPU destekli bir tarayıcıda HTTPS veya yerel adres kullan.':
      'WebGPU is unavailable. Use a WebGPU browser with HTTPS or a local address.'
  } else warning.hidden=true
  for (const a of document.querySelectorAll('.play,.languages a')) {
    if (!warning.hidden) {a.removeAttribute('href');a.setAttribute('aria-disabled','true')}
  }
}
for (const button of controls) button.addEventListener('click',()=>{
  language(button.lang)
  try{ localStorage.setItem('luma.gallery.lang',button.lang) } catch {}
})
let lang=navigator.language.startsWith('tr')?'tr':'en'
try { lang=localStorage.getItem('luma.gallery.lang')||lang } catch {}
language(lang==='tr'?'tr':'en')
