"""Compare a release binary with the site and simulate each operation offline."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

docs = Path(__file__).resolve().parents[1] / 'docs'
exe = Path(sys.argv[1]).resolve(strict=True)

def run(*args, body=None):
    result = subprocess.run([exe, *args], input=json.dumps(body).encode(),
                            capture_output=True, timeout=15,
                            env={**os.environ, 'MELI_MCP_STATE_DIR':state})
    assert result.returncode == 0, (args, result.stdout, result.stderr)
    return json.loads(result.stdout)

def sample(prop):
    if 'enum' in prop:
        return prop['enum'][0]
    return {'string':'123', 'integer':1, 'number':1.0, 'boolean':False,
            'object':{}, 'array':['MLA123','MLA456']}[prop['type']]

with tempfile.TemporaryDirectory() as state:
    ver = run('--version', '--json')
    version = ver['version']
    assert ver['generator_version'] == '0.6.0', ver
    assert f'Versión actual: {version} ' in (docs/'llms.txt').read_text()
    commands = json.loads((docs/'commands.json').read_text())
    examples = json.loads((docs/'requests.json').read_text())
    rows = run('tools','--json')['tools']
    assert {r['command'] for r in run('schema')} == {c['command'] for c in commands}
    assert {c['command'] for c in rows} == {c['command'] for c in commands}
    for c in commands:
        schema = c['inputSchema']
        assert run('describe', c['command'])['inputSchema'] == schema
        direct = run('schema', c['command'])
        assert direct['flags'] == c['flags'] and direct['input_schema'] == schema
        args = {k:sample(schema['properties'][k]) for k in schema.get('required',[])}
        if c['command'] == 'api-request':
            args = {'method':'GET','path':'/users/me'}
        result = run('call', c['command'], '--stdin', '--dry-run', body=args)
        assert result['tool'] == c['tool'] and result['dry_run']
        flags = ['--'+flag+'='+(args[k] if isinstance(args[k], str) else json.dumps(args[k]))
                 for flag,k in c['flags'].items() if k in args]
        for command in (c['command'], c['tool'].replace('_','-')):
            checked = run(command, *flags, '--dry-run')
            assert sorted(checked['fields']) == sorted(result['fields'])
            assert checked == {**result, 'fields':checked['fields']}
        write = not c['annotations']['readOnlyHint'] and c['command'] != 'api-request'
        assert result['requires_confirmation'] == write
    for item in examples:
        result = run('call','api-request','--stdin','--dry-run',body=item['params'])
        assert result['dry_run'] and not result['requires_confirmation']
    assert not list(Path(state).iterdir())
    print(f"{len(commands)} CLI schemas and dry runs, {len(examples)} GET templates OK")
