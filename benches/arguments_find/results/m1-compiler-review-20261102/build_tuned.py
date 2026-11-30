#!/usr/bin/env python3
"""Recompile only GD's two argument units with explicit Apple M1 CPU tuning."""
import json
import os
from pathlib import Path
import shlex
import subprocess

root = Path('/home/kjn/gd-arguments-find-20261102')
review = root / 'target/compiler-review'
toolchain = review / 'toolchain/root'
os.environ['LD_LIBRARY_PATH'] = f'{toolchain}/usr/lib/aarch64-linux-gnu:{toolchain}/usr/lib/llvm-21/lib'

with (review / 'build-tuned.log').open('w') as log:
    for library in ('stdcpp', 'libcpp'):
        build = review / f'clang-{library}'
        output = review / f'clang-{library}-apple-m1'
        output.mkdir(exist_ok=True)
        objects = []
        for entry in json.loads((build / 'compile_commands.json').read_text()):
            filename = Path(entry['file']).name
            if filename not in ('gd_arguments.cpp', 'gd_arguments_shared.cpp'):
                continue
            command = shlex.split(entry['command'])
            command[command.index('-o') + 1] = str(output / (filename + '.o'))
            command += ['-mcpu=apple-m1']
            log.write(shlex.join(command) + '\n'); log.flush()
            subprocess.run(command, cwd=entry['directory'], stdout=log, stderr=log, check=True)
            objects.append(str(output / (filename + '.o')))
        assert len(objects) == 2
        link = shlex.split((build / 'CMakeFiles/arguments_find.dir/link.txt').read_text())
        link[link.index('-o') + 1] = str(output / 'arguments_find')
        first_library = next(i for i, value in enumerate(link) if value.endswith('libgd_core.a'))
        link[first_library:first_library] = objects
        log.write(shlex.join(link) + '\n'); log.flush()
        subprocess.run(link, cwd=build, stdout=log, stderr=log, check=True)
        print(f'{library} apple-m1 argument units built', flush=True)

for name, binary in [
    ('gcc', root / 'target/arguments-find/cpp/arguments_find'),
    ('clang-stdcpp', review / 'clang-stdcpp/arguments_find'),
    ('clang-libcpp', review / 'clang-libcpp/arguments_find'),
    ('clang-stdcpp-apple-m1', review / 'clang-stdcpp-apple-m1/arguments_find'),
    ('clang-libcpp-apple-m1', review / 'clang-libcpp-apple-m1/arguments_find'),
]:
    assembly = subprocess.check_output(['objdump', '-d', '-C', str(binary)], text=True)
    selected = []
    include = False
    for line in assembly.splitlines():
        if line.endswith('>:'):
            include = 'gd::argument::' in line and ('::find(' in line or '::next_s(' in line)
        if include:
            selected.append(line)
    (review / f'{name}-lookup.asm').write_text('\n'.join(selected) + '\n')
