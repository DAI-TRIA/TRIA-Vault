"""Public fictional-demo regression. Reads only the included SQLite database."""
from pathlib import Path
import hashlib
import json
import subprocess

here = Path(__file__).resolve().parent
root = here.parent
db = root / 'examples' / 'demo.sqlite3'
before = hashlib.sha256(db.read_bytes()).hexdigest()
cmd = [str(here / 'vault6n'), '--db', str(db), '--genre', 'genre:demo']

def call(*args):
    return subprocess.check_output(cmd + list(args), cwd=root, text=True)

def ids(*args):
    return [r['id'] for r in json.loads(call(*args))['results']]

assert ids('--near', '星', '--', 'find', '月') == ['B', 'A', 'C']
assert ids('--latest', '--near', '星', '--', 'find', '月') == ['A', 'B', 'C']
assert ids('--latest', '--', 'find', '月') == ['C', 'A', 'B']
assert call('--', 'show', 'A').strip() == '星と月'
assert call('--', 'show', 'B').strip() == '月と星'
assert before == hashlib.sha256(db.read_bytes()).hexdigest()
print('PASS: normal / latest with near / latest without near / read A,B / unchanged demo DB')
