"""Offline smoke test for generated HTML and machine-readable resources."""
import json
import xml.etree.ElementTree as ET
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import urljoin,urlsplit

docs=Path(__file__).resolve().parents[1]/'docs'
base='https://fedeclavero.github.io/mercadolibre-cli/'
pages={}
titles=set()
descriptions=set()

class Page(HTMLParser):
    def __init__(self,html):
        super().__init__()
        self.refs=[]
        self.ids=set()
        self.meta={}
        self.h1=0
        self.title=''
        self.jsonld=''
        self.tag=''
        self.feed(html)
    def handle_starttag(self,tag,attrs):
        self.tag=tag
        a=dict(attrs)
        if 'id' in a:
            assert a['id'] not in self.ids
            self.ids.add(a['id'])
        if tag=='meta':
            self.meta[a.get('name',a.get('property'))]=a.get('content')
        if tag=='link' and a.get('rel')=='canonical':
            self.canonical=a['href']
        if tag=='h1':
            self.h1+=1
        for key in ['href','src']:
            if key in a:
                self.refs.append(a[key])
    def handle_endtag(self,tag):
        self.tag=''
    def handle_data(self,text):
        if self.tag=='title':
            self.title+=text
        if self.tag=='script':
            self.jsonld+=text

for path in docs.rglob('index.html'):
    page=Page(path.read_text())
    url=base+('' if path.parent==docs else str(path.parent.relative_to(docs))+'/')
    assert page.h1==1 and page.canonical==page.meta['og:url']==url
    assert page.title and page.title not in titles
    assert page.meta['description'] and page.meta['description'] not in descriptions
    assert json.loads(page.jsonld)['@graph']
    titles.add(page.title)
    descriptions.add(page.meta['description'])
    pages[url]=page
for url,page in pages.items():
    for ref in page.refs+[page.meta['og:image']]:
        resolved=urljoin(url,ref)
        if resolved.startswith(base):
            target=resolved.split('#')[0]
            assert target in pages or (docs/target[len(base):]).is_file(),resolved
            anchor=urlsplit(resolved).fragment
            if anchor:
                assert anchor in pages[target].ids,resolved
assert set(pages)=={e.text for e in ET.parse(docs/'sitemap.xml').findall('.//{*}loc')}
commands=json.loads((docs/'commands.json').read_text())
assert all(c['command'] in pages[base+'comandos/'].ids for c in commands)
print(f'{len(pages)} pages, {len(commands)} commands, metadata, sitemap and internal links OK')
