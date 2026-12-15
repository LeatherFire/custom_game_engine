// İsteğe bağlı, ağ erişimli yenileme. Çevrimdışı doğrulama bu komutu çağırmaz.
import { execFileSync } from 'node:child_process'
import { writeFileSync, readFileSync } from 'node:fs'
import { join } from 'node:path'

const cache = process.argv[2]
function read(file, url) {
  return cache ? readFileSync(join(cache, file), 'utf8') :
    execFileSync('curl', ['-fsSL','--retry','2','--max-time','60',url], {encoding:'utf8',maxBuffer:32*1024*1024})
}
const map = read('map.xml','https://dev.epicgames.com/documentation/sitemap.xml')
const parts = [...map.matchAll(/<loc>(https:\/\/dev\.epicgames\.com\/community\/api\/documentation\/sitemaps\/unreal_engine\/external\/sitemap_(\d+)\.xml)<\/loc>/g)]
if (!parts.length) throw Error('Epic site haritasında Unreal bölümü bulunamadı')
const pages = new Set()
for (const [,url,id] of parts) {
  const xml = read('ext'+id,url)
  if (!xml.includes('</urlset>')) throw Error('Eksik XML '+url)
  for (const [link] of xml.matchAll(/<xhtml:link\b[^>]+>/g)) {
    if (!link.includes('hreflang="en-US"')) continue
    const slug = link.match(/href="https:\/\/dev\.epicgames\.com\/documentation\/unreal-engine\/([\w.-]+)\?lang=en-US"/)?.[1]
    if (slug) pages.add(slug)
  }
}
if (!pages.size) throw Error('İngilizce belge adresi bulunamadı')
writeFileSync('roadmap/unreal/epic.txt',[...pages].sort().join('\n')+'\n')
console.log(parts.length, 'dizin dosyası,', pages.size, 'benzersiz bağlantı')
