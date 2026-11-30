"""Legge da CHANGELOG.md la sezione di una versione (da '## <versione>' alla '## ' dopo). Uso: python tools/changelog.py 0.2.0"""
import os, re, sys

def sezione(versione):
    f = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'CHANGELOG.md')
    if not os.path.exists(f):
        return ''
    t = open(f, encoding='utf-8').read()
    m = re.search(r'^## ' + re.escape(versione) + r'\b[^\n]*\n(.*?)(?=^## |\Z)', t, re.S | re.M)
    return m.group(1).strip() if m else ''

if __name__ == '__main__':
    print(sezione(sys.argv[1]))
