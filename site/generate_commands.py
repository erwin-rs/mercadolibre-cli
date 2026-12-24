"""Optional developer tool. Print a reviewed Cli-craft 0.6.0 flag map without private paths."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

exe = Path(sys.argv[1]).resolve(strict=True)
with tempfile.TemporaryDirectory() as tmp:
    profile = Path(tmp) / 'stdio.json'
    output = Path(tmp) / 'generated'
    profile.write_text(json.dumps({'command':str(exe), 'args':['serve']}))
    subprocess.run(['cli-craft', 'generate', '--mcp', profile, '--name', 'mercadolibre',
                    '--output', output], check=True, stdout=subprocess.DEVNULL,
                   env={**os.environ, 'MELI_MCP_STATE_DIR':tmp})
    commands = json.loads((output/'commands.json').read_text())['commands']
    result = {op['command'].removeprefix('meli-'):{'tool':op['id'], 'flags':op['flags']}
              for op in commands}
    assert len(result) == len(commands)
    print(json.dumps(result, indent=2))
