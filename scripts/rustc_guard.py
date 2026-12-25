#!/usr/bin/env python3
"""Require the resource guard and enforce the workspace's extraction lints."""
import os
from pathlib import Path
import sys
if __package__:
    from .resource_limits import managed_context
    from .build_platform import exec_process
else:
    from resource_limits import managed_context
    from build_platform import exec_process

if managed_context() is None:
    sys.exit('Rust compilation requires the bounded runner: python3 scripts/resource_guard.py -- cargo <command>')
if len(sys.argv) < 2:
    sys.exit('missing rustc command')
command = sys.argv[1:]
# Cargo nests the workspace compiler inside this resource guard. Third-party
# dependencies use rustc directly. The fixture macro is only used by tests.
test_target = '--test' in command or os.environ.get('CARGO_PKG_NAME') == 'rustmage-test-access'
if Path(command[0]).stem == 'clippy-driver' and not test_target:
    command.extend(['-Dclippy::unwrap_used', '-Dclippy::expect_used'])
if sys.platform == 'win32':
    from portable_guard import run_compiler
    sys.exit(run_compiler(command))
exec_process(command)
