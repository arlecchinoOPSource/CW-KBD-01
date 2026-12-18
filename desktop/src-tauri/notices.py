"""Writes THIRD-PARTY-NOTICES.txt: the license texts of every crate and npm package the app ships.

Run from desktop/ after `cargo fetch` and `npm ci`: python3 src-tauri/notices.py
CI runs it with --check and fails if the committed file is stale.
"""
import json, subprocess, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent
OUT = ROOT / 'THIRD-PARTY-NOTICES.txt'
NAMES = ('LICENSE', 'LICENCE', 'COPYING', 'NOTICE', 'UNLICENSE')


def texts(folder):
    found = sorted(p for p in folder.iterdir() if p.is_file() and p.name.upper().startswith(NAMES))
    return [(p.name, p.read_text(encoding='utf-8', errors='replace').replace('\r\n', '\n').strip()) for p in found]


def crates():
    meta = json.loads(subprocess.check_output(
        ['cargo', 'metadata', '--format-version', '1', '--locked'], cwd=ROOT))
    used = {n['id'] for n in meta['resolve']['nodes']}
    for p in meta['packages']:
        if p['id'] in used and p['source']:  # skip this app itself
            yield p['name'], p['version'], p.get('license') or 'see files', p.get('repository') or '', Path(p['manifest_path']).parent


def npm():
    lock = json.loads((ROOT.parent / 'package-lock.json').read_text())
    for key, p in lock['packages'].items():
        if key and not p.get('dev'):
            yield key.split('node_modules/')[-1], p['version'], p.get('license', ''), '', ROOT.parent / key


def render():
    parts = ['Third-party software in CW-KBD-01\n\nCW-KBD-01 itself is MIT licensed (LICENSE). It includes the packages below, '
             'each under its own license. Crates under MPL-2.0 are used unmodified; their source is at the repository '
             'listed for each. Sound sample notices ship with each cartridge in sounds/*/LICENSES.\n']
    packages = sorted(set(crates()) | set(npm()), key=lambda c: (c[0].lower(), c[1]))
    # A few published crates omit their license file. They get the standard text of each license they name,
    # copied from another shipped package that is under that license alone.
    standard, used, seen = {}, set(), {}
    for name, version, licence, repo, folder in packages:
        files = texts(folder) if folder.is_dir() else []
        if len(files) == 1 and ' ' not in licence and '/' not in licence:
            standard.setdefault(licence, (name, files[0][1]))
    for name, version, licence, repo, folder in packages:
        files = texts(folder) if folder.is_dir() else []
        head = '=' * 78 + f'\n{name} {version}\nLicense: {licence}' + (f'\nSource: {repo}' if repo else '') + '\n'
        if not files:
            # Under an "A OR B" choice, CW-KBD-01 takes the first option that has a standard text.
            options = licence.replace('(', ' ').replace(')', ' ').replace('/', ' OR ').split(' OR ')
            pick = next((o.strip() for o in options if o.strip() in standard), None)
            if not pick:
                sys.exit(f'{name} {version}: no license file and no standard text for {licence}')
            used.add(pick)
            files = [('(no license file published)', f'Used under {pick}; standard text at the end of this file.')]
        parts.append(head)
        for fname, text in files:
            # Identical texts (mostly Apache-2.0) are printed once and referenced afterwards.
            if text in seen:
                parts.append(f'--- {fname}: identical to {seen[text]}\n')
            else:
                seen[text] = f'{fname} of {name} {version}'
                parts.append(f'--- {fname}\n{text}\n')
    for spdx in sorted(used):
        source, text = standard[spdx]
        parts.append('=' * 78 + f'\nStandard license text: {spdx} (as published with {source})\n\n{text}\n')
    return '\n'.join(parts)


if __name__ == '__main__':
    text = render()
    if '--check' in sys.argv:
        if OUT.read_text(encoding='utf-8') != text:
            sys.exit('THIRD-PARTY-NOTICES.txt is stale: run python3 src-tauri/notices.py')
        print('notices current')
    else:
        OUT.write_text(text, encoding='utf-8', newline='\n')
        print(f'wrote {OUT.name}: {text.count("=" * 78)} packages')
