import json
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[2]
KEYS = ROOT / 'src/lang_keys.rs'


def ident(key):
    value = 0xcbf29ce484222325
    for byte in key.encode('utf-8'):
        value = ((value ^ byte) * 0x100000001b3) & ((1 << 64) - 1)
    return 'msg-' + format(value, '016x')


def keys_from_source():
    source = '\n'.join(path.read_text() for path in (ROOT / 'src').rglob('*.rs') if path.name != KEYS.name)
    singles = set(re.findall(r'\btr!\s*\(\s*"((?:\\.|[^"\\])*)"', source))
    plain = set(re.findall(r'\btr!\s*\(\s*"((?:\\.|[^"\\])*)"\s*\)', source))
    plurals = re.findall(r'\btrn!\s*\(\s*[^,]+,\s*"((?:\\.|[^"\\])*)"\s*,\s*"((?:\\.|[^"\\])*)"', source)
    plural_many = {many for _, many in plurals}
    plain -= plural_many
    assert all(not re.search(r'\{[0-9]+\}', key) for key in plain)
    return plain, singles | {key for pair in plurals for key in pair}


def existing_keys():
    if not KEYS.exists():
        return set()
    text = KEYS.read_text()
    section = re.search(r'pub const ALL_KEYS: &\[&str\] = &\[(.*?)\];', text, re.S)
    if section is None:
        return set()
    return {json.loads(key) for key in re.findall(r'^    (".*"),$', section.group(1), re.M)}


def rust_list(name, entries):
    return 'pub const ' + name + ': &[&str] = &[\n' + ''.join(
        '    ' + json.dumps(key, ensure_ascii=False) + ',\n' for key in sorted(entries)) + '];\n'


if __name__ == '__main__':
    plain, source_keys = keys_from_source()
    KEYS.write_text(rust_list('PLAIN_KEYS', plain) + rust_list('ALL_KEYS', source_keys | existing_keys()))
    english = (ROOT / 'assets/lang/en.ftl').read_text()
    ids = set(re.findall(r'^(msg-[0-9a-f]{16}) =', english, re.M))
    for key in sorted(source_keys):
        if ident(key) not in ids:
            print(f'Missing English message: {ident(key)} = {key}')
