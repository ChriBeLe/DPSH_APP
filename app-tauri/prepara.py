"""Copia dist/DPSH.html (costruito da build.py) in app-tauri/frontend/index.html.
Non tocca src/, web/ né dist/. Uso: python build.py && python app-tauri/prepara.py"""
import os, shutil, sys
R = os.path.dirname(os.path.abspath(__file__))
da = os.path.join(R, '..', 'dist', 'DPSH.html')
if not os.path.exists(da):
    sys.exit('manca dist/DPSH.html: prima python build.py')
os.makedirs(os.path.join(R, 'frontend'), exist_ok=True)
shutil.copyfile(da, os.path.join(R, 'frontend', 'index.html'))
print('frontend/index.html pronto')
