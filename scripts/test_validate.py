"""Validator orchestration contracts; external commands are deterministic fixtures."""
import contextlib
import hashlib
import io
import json
import os
from pathlib import Path
import re
import tempfile
import unittest
from unittest.mock import patch

import validate
import run_native_tests as native


class ValidatorTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.directory = Path(self.temporary.name).resolve()
        self.root = self.directory/'checkout'
        self.cache = self.directory/'cache'
        (self.root/'src/card_definitions').mkdir(parents=True)
        (self.root/'data/standard').mkdir(parents=True)
        (self.root/'data/standard/coverage.json').write_text(
            json.dumps({'implemented_standard_cards': 7}))
        self.source = self.root/'src/lib.rs'
        self.source.write_text('first source revision\n')
        self.commands = []
        self.command_timeouts = []
        self.python_libraries = []
        self.library_bytes = b'first compiled library'
        self.release_exit = 0
        self.on_command = lambda command: None
        self.active = set()
        self.previous_cwd = Path.cwd()
        self.addCleanup(os.chdir, self.previous_cwd)
        patches = [
            patch.object(validate, 'ROOT', self.root),
            patch.object(validate, 'managed_context', return_value=Path('/fixture-cgroup')),
            patch.object(validate, 'active_peers', side_effect=lambda: self.active),
            patch.object(validate, 'source_files', side_effect=self.source_files),
            patch.object(validate, 'run_command', side_effect=self.run_command),
            patch.object(validate.subprocess, 'check_output', return_value='fixture-head\n'),
            patch.object(validate.signal, 'signal'),
            patch.object(validate, 'exec_process', side_effect=AssertionError('unexpected guard re-entry')),
            patch.dict(os.environ, {'XDG_CACHE_HOME': str(self.cache)}),
        ]
        for mocked in patches:
            mocked.start()
            self.addCleanup(mocked.stop)
        os.environ.pop('CARGO_TARGET_DIR', None)
        os.environ.pop('RUSTMAGE_LIBRARY', None)
        os.environ.pop('RUSTMAGE_TDM_EVIDENCE_DIR', None)

    def source_files(self):
        return {'src/lib.rs': hashlib.sha256(self.source.read_bytes()).hexdigest()}

    def run_command(self, command, *, env, log, timeout):
        command = [str(argument) for argument in command]
        target = Path(env['CARGO_TARGET_DIR'])
        self.commands.append((command, dict(env)))
        self.command_timeouts.append(timeout)
        target.mkdir(parents=True, exist_ok=True)
        log = Path(log)
        log.parent.mkdir(parents=True, exist_ok=True)
        log.write_text('fixture command completed\n')
        status = 0
        if 'scripts/run_native_tests.py' in command:
            intermediate = target/'debug/incremental/fixture.o'
            intermediate.parent.mkdir(parents=True, exist_ok=True)
            intermediate.write_bytes(b'reusable compiled object')
        if command[:2] == ['cargo', 'build']:
            status = self.release_exit
            if status == 0:
                library = target/'release'/validate.library_name()
                library.parent.mkdir(parents=True, exist_ok=True)
                library.write_bytes(self.library_bytes)
        if 'scripts/python_tests.py' in command:
            library = Path(env['RUSTMAGE_LIBRARY'])
            self.python_libraries.append((library, library.read_bytes()))
        if Path(command[0]).name == validate.executable_name('benchmark'):
            log.write_text(json.dumps({'games': 2, 'games_per_second': 200}))
        self.on_command(command)
        return dict(command=command, exit=status, seconds=0.001, log=str(log),
                    timed_out=False, orphaned_processes=False)

    def reports(self):
        return set(self.cache.glob('rustmage-validation-*/report/result.json'))

    def invoke(self, *arguments):
        before = self.reports()
        first_command = len(self.commands)
        with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
            status = validate.main(list(arguments))
        new_reports = self.reports() - before
        self.assertEqual(len(new_reports), 1)
        path = new_reports.pop()
        return status, path, json.loads(path.read_text()), self.commands[first_command:]

    def assert_snapshot(self, report_path, report, expected_bytes):
        library, consumed = self.python_libraries[-1]
        self.assertEqual(consumed, expected_bytes)
        self.assertTrue(library.is_relative_to(report_path.parent/'libraries'))
        self.assertFalse(library.is_symlink())
        self.assertEqual(library.read_bytes(), expected_bytes)
        self.assertEqual(report['shared_libraries'][str(library)],
                         hashlib.sha256(expected_bytes).hexdigest())
        mutable = Path(report['target'])/'release'/validate.library_name()
        self.assertNotEqual(library.stat().st_ino, mutable.stat().st_ino)
        return library

    def test_repeated_runs_reuse_builds_rerun_checks_and_keep_independent_evidence(self):
        status, first_path, first, first_commands = self.invoke('--release', '--python', 'smoke')
        self.assertEqual(status, 0)
        self.assertTrue(first['success'])
        self.assertFalse(first['target_preexisting'])
        self.assertFalse(first['fresh_target'])
        target = Path(first['target'])
        self.assertTrue(target.is_relative_to(self.cache/'rustmage-targets'))
        original_snapshot = self.assert_snapshot(first_path, first, self.library_bytes)
        original_digest = first['shared_libraries'][str(original_snapshot)]
        object_file = target/'debug/incremental/fixture.o'
        self.assertEqual(object_file.read_bytes(), b'reusable compiled object')
        sentinel = target/'preserve-unrelated-build-output'
        sentinel.write_bytes(b'keep me')

        status, unchanged_path, unchanged, unchanged_commands = self.invoke(
            '--release', '--python', 'smoke')
        self.assertEqual(status, 0)
        self.assertEqual(first['target'], unchanged['target'])
        self.assertTrue(unchanged['target_preexisting'])
        self.assertNotEqual(first_path, unchanged_path)
        self.assertEqual(first['input_sha256'], unchanged['input_sha256'])
        self.assertEqual([phase['name'] for phase in first['phases']],
                         [phase['name'] for phase in unchanged['phases']])
        self.assertEqual(len(first_commands), len(unchanged_commands))
        self.assert_snapshot(unchanged_path, unchanged, self.library_bytes)

        self.source.write_text('second source revision\n')
        self.library_bytes = b'second compiled library'
        status, second_path, second, second_commands = self.invoke('--release', '--python', 'smoke')
        self.assertEqual(status, 0)
        self.assertEqual(first['target'], second['target'])
        self.assertTrue(second['target_preexisting'])
        self.assertNotEqual(first_path, second_path)
        self.assertNotEqual(first['input_sha256'], second['input_sha256'])
        self.assertTrue(first['input_sha256'])
        self.assertEqual(first['changed'], [])
        self.assertEqual(second['changed'], [])
        required_phases = {'source pins', 'format', 'card format', 'script contracts',
                           'clippy', 'native assurance', 'release build',
                           'simulation sample', 'fixture macro', 'Python assurance'}
        self.assertTrue(required_phases.issubset({phase['name'] for phase in first['phases']}))
        self.assertEqual([phase['name'] for phase in first['phases']],
                         [phase['name'] for phase in second['phases']])
        self.assertEqual(len(first_commands), len(second_commands))
        self.assertEqual(sentinel.read_bytes(), b'keep me')
        self.assertTrue(object_file.is_file())
        second_snapshot = self.assert_snapshot(second_path, second, self.library_bytes)
        self.assertNotEqual(original_snapshot, second_snapshot)
        self.assertEqual(hashlib.sha256(original_snapshot.read_bytes()).hexdigest(), original_digest)
        self.assertEqual(json.loads(first_path.read_text()), first)

    def test_native_game_evidence_is_unique_retained_and_outside_disposable_targets(self):
        consumed = []

        def record_game_evidence(command):
            if 'scripts/run_native_tests.py' in command:
                directory = Path(self.commands[-1][1]['RUSTMAGE_TDM_EVIDENCE_DIR'])
                directory.mkdir(parents=True)
                (directory/'receipt.json').write_text('retained game evidence')
                consumed.append(directory)

        self.on_command = record_game_evidence
        for arguments in [(), ('--fresh',)]:
            status, path, report, commands = self.invoke(*arguments)
            self.assertEqual(status, 0)
            directory = consumed[-1]
            self.assertEqual(directory, path.parent/'tdm-games')
            self.assertEqual(report['game_evidence_directory'], str(directory))
            self.assertFalse(directory.is_relative_to(Path(report['target'])))
            self.assertTrue(all(env['RUSTMAGE_TDM_EVIDENCE_DIR'] == str(directory)
                                for _, env in commands))
        self.assertNotEqual(consumed[0], consumed[1])
        for directory in consumed:
            self.assertEqual((directory/'receipt.json').read_text(), 'retained game evidence')

    def test_explicit_game_evidence_location_is_preserved_without_touching_existing_files(self):
        directory = self.directory/'explicit-game-evidence'
        directory.mkdir()
        receipt = directory/'existing-receipt.json'
        receipt.write_text('previous evidence')
        os.environ['RUSTMAGE_TDM_EVIDENCE_DIR'] = str(directory)
        status, _, report, commands = self.invoke()
        self.assertEqual(status, 0)
        self.assertEqual(report['game_evidence_directory'], str(directory))
        self.assertTrue(all(env['RUSTMAGE_TDM_EVIDENCE_DIR'] == str(directory)
                            for _, env in commands))
        self.assertEqual(receipt.read_text(), 'previous evidence')

    def test_native_suite_budget_fits_inside_parent_deadline(self):
        workflow = (Path(__file__).resolve().parents[1]/'.github/workflows/ci.yml').read_text()
        workflow_limits = re.findall(
            r"timeout-minutes: \$\{\{ matrix\.os == 'windows-latest' && (\d+) \|\| (\d+) \}\}",
            workflow)
        self.assertEqual(len(workflow_limits), 2, 'expected job and validation step deadlines')
        for platform, compile_budget, suite_budget, m21_budget, lint_budget, release_budget, parent_budget in [
            ('linux', 2100, 1740, '330', 600, 900, 5700),
            ('darwin', 3300, 2250, '480', 600, 900, 7500),
            ('win32', 6000, 3000, '660', 1500, 1800, 13000),
        ]:
            with self.subTest(platform=platform), patch.object(validate.sys, 'platform', platform):
                first_command = len(self.command_timeouts)
                status, _, report, commands = self.invoke('--release', '--python', 'smoke')
                timeouts = self.command_timeouts[first_command:]
                self.assertEqual(status, 0)
                format_index = next(i for i, (command, _) in enumerate(commands)
                                    if 'scripts/format_workspace.py' in command)
                self.assertEqual(timeouts[format_index], 90 if platform == 'win32' else 45)
                contracts_index = next(i for i, (command, _) in enumerate(commands)
                                       if 'scripts/test_assurance_runner.py' in command)
                self.assertEqual(timeouts[contracts_index], 90 if platform == 'win32' else 60)
                index = next(i for i, (command, _) in enumerate(commands)
                             if 'scripts/run_native_tests.py' in command)
                command = commands[index][0]
                self.assertEqual(int(command[command.index('--compile-timeout') + 1]),
                                 compile_budget)
                self.assertEqual(int(command[command.index('--suite-timeout') + 1]),
                                 suite_budget)
                self.assertEqual(command[command.index('--test-timeout') + 1], '180')
                case_index = command.index('--case-timeout')
                self.assertEqual(command[case_index + 1:case_index + 3],
                                 ['core_set_2021_complete_games_shrines_and_fliers', m21_budget])
                self.assertEqual(timeouts[index], compile_budget + suite_budget + 20)
                lint_index = next(i for i, (command, _) in enumerate(commands)
                                  if command[:2] == ['cargo', 'clippy'])
                self.assertEqual(timeouts[lint_index], lint_budget)
                release_index = next(i for i, (command, _) in enumerate(commands)
                                     if command[:2] == ['cargo', 'build'])
                self.assertIn(['cargo', 'test', '-p', 'rustmage-test-access', '--test', 'fixture'],
                              [command for command, _ in commands])
                self.assertEqual(commands[release_index][0],
                                 ['cargo', 'build', '--release', '--lib', '--bin', 'benchmark'])
                self.assertEqual(timeouts[release_index], release_budget)
                self.assertEqual(report['timeout_seconds'], parent_budget)
                self.assertLess(timeouts[index], parent_budget)
                self.assertLess(sum(timeouts), parent_budget)
                job_minutes, step_minutes = (
                    int(limits[0 if platform == 'win32' else 1]) for limits in workflow_limits)
                self.assertLess(parent_budget, step_minutes * 60)
                self.assertGreaterEqual(job_minutes - step_minutes, 10)
                self.assertTrue(report['success'])

    def test_environment_target_is_reused_and_explicit_target_takes_precedence(self):
        environment_target = self.directory/'environment-target'
        environment_target.mkdir()
        sentinel = environment_target/'cached-object'
        sentinel.write_bytes(b'cached')
        os.environ['CARGO_TARGET_DIR'] = str(environment_target)
        status, _, report, _ = self.invoke()
        self.assertEqual(status, 0)
        self.assertEqual(Path(report['target']), environment_target)
        self.assertTrue(report['target_preexisting'])
        self.assertEqual(sentinel.read_bytes(), b'cached')
        explicit_target = self.directory/'explicit-target'
        status, _, report, commands = self.invoke('--target-dir', str(explicit_target))
        self.assertEqual(status, 0)
        self.assertEqual(Path(report['target']), explicit_target)
        self.assertTrue(all(Path(env['CARGO_TARGET_DIR']) == explicit_target for _, env in commands))

    def test_failed_release_never_publishes_or_consumes_a_stale_library(self):
        target = self.directory/'reused-target'
        stale = target/'release'/validate.library_name()
        stale.parent.mkdir(parents=True)
        stale.write_bytes(b'stale library from an earlier build')
        self.release_exit = 9
        status, _, report, commands = self.invoke('--target-dir', str(target), '--python', 'smoke')
        self.assertNotEqual(status, 0)
        self.assertFalse(report['success'])
        self.assertEqual(report['shared_libraries'], {})
        self.assertEqual(self.python_libraries, [])
        self.assertFalse(any('scripts/python_tests.py' in command for command, _ in commands))
        self.assertEqual(stale.read_bytes(), b'stale library from an earlier build')
        self.assertTrue((target/'debug/incremental/fixture.o').is_file())

    def native_artifact_fixture(self, command):
        directory = Path(command[command.index('--report') + 1]).parent
        target = Path(self.commands[-1][1]['CARGO_TARGET_DIR'])/'debug'
        library = target/'deps'/validate.library_name()
        benchmark = target/validate.executable_name('benchmark')
        library.parent.mkdir(parents=True, exist_ok=True)
        library.write_bytes(self.library_bytes)
        benchmark.write_bytes(b'benchmark fixture')
        header = dict(reason='compiler-artifact', manifest_path=str(self.root/'Cargo.toml'),
                      profile={'test': False}, fresh=True)
        messages = [
            dict(header, target={'name': 'rustmage', 'kind': ['rlib', 'cdylib']},
                 executable=None, filenames=[str(library.with_suffix('.rlib')), str(library)]),
            dict(header, target={'name': 'benchmark', 'kind': ['bin']},
                 executable=str(benchmark), filenames=[str(benchmark)]),
        ]
        (directory/'native.json').write_text(json.dumps({
            'success': True, 'terminal': True, 'active_processes': [],
            'retired_native_test_binaries': 1, 'retired_native_test_bytes': 32,
        }))
        return directory/'native-compile.log', messages

    def test_ci_uses_test_profile_receipts_for_simulation_standard_and_python(self):
        def emit_receipts(command):
            if 'scripts/run_native_tests.py' in command:
                log, messages = self.native_artifact_fixture(command)
                # Batched native runs repeat receipts for shared artifacts.
                log.write_text('Compiling rustmage\n' + '\n'.join(map(json.dumps, messages * 2)))

        self.on_command = emit_receipts
        for platform, case_seconds, suite_seconds, m21_seconds, lint_seconds in [
            ('linux', '180', '2250', '480', 600), ('darwin', '180', '2250', '480', 780),
            ('win32', '240', '3400', '660', 1500),
        ]:
            with self.subTest(platform=platform), patch.object(validate.sys, 'platform', platform):
                retire = ['--retire-native-binaries'] if platform == 'darwin' else []
                first_command = len(self.command_timeouts)
                status, path, report, commands = self.invoke('--test-artifacts', '--python', 'smoke', *retire)
                self.assertEqual(status, 0)
                format_index = next(i for i, (command, _) in enumerate(commands)
                                    if 'scripts/format_workspace.py' in command)
                self.assertEqual(self.command_timeouts[first_command + format_index],
                                 45 if platform == 'linux' else 90)
                contracts_index = next(i for i, (command, _) in enumerate(commands)
                                       if 'scripts/test_assurance_runner.py' in command)
                self.assertEqual(self.command_timeouts[first_command + contracts_index],
                                 90 if platform in ('win32', 'darwin') else 60)
                lint_index = next(i for i, (command, _) in enumerate(commands)
                                  if command[:2] == ['cargo', 'clippy'])
                self.assertEqual(self.command_timeouts[first_command + lint_index], lint_seconds)
                # Test-only fixture implementations must not hide production type errors.
                production = ['cargo', 'check', '--locked', '-p', 'rustmage-funding', '--lib']
                self.assertIn(production, [command for command, _ in commands])
                self.assertLess(next(i for i, (command, _) in enumerate(commands) if command == production),
                                next(i for i, (command, _) in enumerate(commands)
                                     if 'scripts/run_native_tests.py' in command))
                native_command = next(command for command, _ in commands if 'scripts/run_native_tests.py' in command)
                self.assertEqual(native_command[native_command.index('--suite-timeout') + 1], suite_seconds)
                self.assertEqual(native_command[native_command.index('--test-timeout') + 1], case_seconds)
                case_index = native_command.index('--case-timeout')
                self.assertEqual(native_command[case_index + 1:case_index + 3],
                                 ['core_set_2021_complete_games_shrines_and_fliers', m21_seconds])
                self.assertLess(sum(self.command_timeouts[first_command:]), report['timeout_seconds'])
                self.assertFalse(any(command[:2] == ['cargo', 'build'] for command, _ in commands))
                self.assertIn(['cargo', 'test', '-p', 'rustmage-test-access', '--test', 'fixture'],
                              [command for command, _ in commands])
                debug = Path(report['target'])/'debug'
                binary = str(debug/validate.executable_name('benchmark'))
                self.assertEqual([command for command, _ in commands if command[0] == binary],
                                 [[binary, '10'], [binary, '--standard-smoke', '1']])
                library, consumed = self.python_libraries[-1]
                self.assertEqual(consumed, self.library_bytes)
                self.assertEqual(library, path.parent/'libraries'/validate.library_name())
                self.assertFalse(library.samefile(debug/'deps'/validate.library_name()))
                self.assertEqual(report['shared_libraries'], {str(library): validate.sha(library)})
                self.assertEqual(report['retired_native_test_binaries'], int(bool(retire)))

    def test_ci_rejects_stale_files_without_matching_cargo_receipts(self):
        def run_with_invalid_receipt(command):
            if 'scripts/run_native_tests.py' in command:
                log, messages = self.native_artifact_fixture(command)
                library, executable = messages
                if fault == 'missing binary':
                    messages.remove(executable)
                elif fault == 'other package':
                    library['manifest_path'] = str(self.root/'crates/engine/Cargo.toml')
                elif fault == 'test harness':
                    executable['profile'] = {'test': True}
                elif fault == 'other filename':
                    library['filenames'] = [str(self.directory/'old'/validate.library_name())]
                log.write_text('\n'.join(map(json.dumps, messages)))

        self.on_command = run_with_invalid_receipt
        for fault in ('missing binary', 'other package', 'test harness', 'other filename'):
            with self.subTest(fault=fault):
                status, _, report, _ = self.invoke('--test-artifacts', '--python', 'smoke')
                self.assertNotEqual(status, 0)
                self.assertIn('native test compilation did not report', report['error'])
                self.assertEqual(report['shared_libraries'], {})
                self.assertEqual(self.python_libraries, [])
                self.assertEqual(report['phases'][-1]['name'], 'native assurance')

    def test_ci_profile_and_release_are_mutually_exclusive(self):
        self.assert_rejected_before_execution('--release', '--test-artifacts')

    def test_ci_retires_only_completed_test_executables_before_release(self):
        target = self.directory/'ci-target'
        executable = target/'debug/deps'/('trk_fixture-123' +
                                           ('.exe' if os.name == 'nt' else ''))
        dependency = target/'debug/deps/librustmage_core.rlib'
        preserved = target/'debug/incremental/fixture.o'

        def native_report_and_release_check(command):
            if 'scripts/run_native_tests.py' in command:
                executable.parent.mkdir(parents=True, exist_ok=True)
                executable.write_bytes(b'completed native test executable')
                dependency.write_bytes(b'reusable dependency')
                self.assertIn('--retire-binaries', command)
                count, reclaimed = native.retire_test_binaries([executable], target)
                report = Path(command[command.index('--report') + 1])
                report.write_text(json.dumps({
                    'success': True, 'terminal': True, 'active_processes': [],
                    'binaries': [{'binary': str(executable)}],
                    'retired_native_test_binaries': count,
                    'retired_native_test_bytes': reclaimed,
                }))
            if command[:2] == ['cargo', 'build']:
                self.assertFalse(executable.exists())
                self.assertEqual(dependency.read_bytes(), b'reusable dependency')
                self.assertEqual(preserved.read_bytes(), b'reusable compiled object')

        self.on_command = native_report_and_release_check
        with patch.object(native, 'active_peers', return_value=set()):
            status, path, report, _ = self.invoke(
                '--target-dir', str(target), '--release', '--python', 'smoke',
                '--retire-native-binaries')
        self.assertEqual(status, 0)
        self.assertTrue(report['success'])
        self.assertEqual(report['retired_native_test_binaries'], 1)
        self.assertGreater(report['retired_native_test_bytes'], 0)
        self.assertFalse(executable.exists())
        self.assertEqual(dependency.read_bytes(), b'reusable dependency')
        self.assert_snapshot(path, report, self.library_bytes)

    def test_ci_retirement_rejects_an_unsafe_report_before_removing_any_binary(self):
        target = self.directory/'ci-target'
        executable = target/'debug/deps'/('trk_fixture-123' +
                                           ('.exe' if os.name == 'nt' else ''))
        executable.parent.mkdir(parents=True)
        executable.write_bytes(b'completed native test executable')
        outside = self.directory/('outside' + ('.exe' if os.name == 'nt' else ''))
        outside.write_bytes(b'not a Cargo test output')
        with self.assertRaisesRegex(RuntimeError, 'outside the Cargo test outputs'):
            native.retire_test_binaries([executable, outside], target)
        self.assertTrue(executable.exists())
        self.assertTrue(outside.exists())

    def test_source_changes_during_a_run_invalidate_the_result(self):
        def change_source(command):
            if command[:2] == ['cargo', 'clippy']:
                self.source.write_text('changed while a consuming phase was running\n')
        self.on_command = change_source
        status, _, report, _ = self.invoke()
        self.assertNotEqual(status, 0)
        self.assertFalse(report['success'])
        self.assertEqual(report['changed'], ['src/lib.rs'])
        self.assertEqual(report['files_verified'], 1)

    def assert_rejected_before_execution(self, *arguments):
        before = len(self.commands)
        with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
            try:
                status = validate.main(list(arguments))
            except SystemExit as error:
                status = error.code
        self.assertNotEqual(status, 0)
        self.assertEqual(len(self.commands), before)

    def test_source_tree_and_legacy_retained_targets_are_rejected_before_commands(self):
        self.assert_rejected_before_execution('--target-dir', str(self.root/'target'))
        alias = self.directory/'source-alias'
        if os.name == 'nt':
            # Directory junctions do not require Windows symlink privilege.
            import subprocess
            subprocess.run(['cmd', '/c', 'mklink', '/J', str(alias), str(self.root)],
                           check=True, capture_output=True)
        else:
            alias.symlink_to(self.root, target_is_directory=True)
        self.assert_rejected_before_execution('--target-dir', str(alias/'target'))
        legacy = self.directory/'legacy-target'
        (legacy/'report').mkdir(parents=True)
        pinned = legacy/'release'/validate.library_name()
        pinned.parent.mkdir()
        pinned_bytes = b'library pinned by a prior validation report'
        pinned.write_bytes(pinned_bytes)
        marker = legacy/'report/result.json'
        marker.write_text(json.dumps({'shared_libraries': {
            str(pinned): hashlib.sha256(pinned_bytes).hexdigest()}}))
        marker_bytes = marker.read_bytes()
        self.assert_rejected_before_execution('--target-dir', str(legacy))
        self.assertEqual(pinned.read_bytes(), pinned_bytes)
        self.assertFalse(pinned.is_symlink())
        self.assertEqual(marker.read_bytes(), marker_bytes)

    def test_fresh_target_is_disposable_after_snapshot_and_does_not_use_environment_target(self):
        reusable = self.directory/'environment-target'
        reusable.mkdir()
        sentinel = reusable/'cached-object'
        sentinel.write_bytes(b'keep cached build')
        os.environ['CARGO_TARGET_DIR'] = str(reusable)
        status, path, report, commands = self.invoke('--fresh', '--python', 'smoke')
        self.assertEqual(status, 0)
        self.assertEqual([command for command, _ in commands if command[:2] == ['cargo', 'build']],
                         [['cargo', 'build', '--release', '--lib']])
        self.assertTrue(report['fresh_target'])
        target = Path(report['target'])
        self.assertNotEqual(target, reusable)
        library, consumed = self.python_libraries[-1]
        self.assertEqual(consumed, self.library_bytes)
        self.assertTrue(library.is_relative_to(path.parent/'libraries'))
        self.assertEqual(library.read_bytes(), self.library_bytes)
        self.assertEqual(report['shared_libraries'][str(library)],
                         hashlib.sha256(self.library_bytes).hexdigest())
        self.assertEqual([entry for entry in target.rglob('*') if entry.is_file()], [])
        self.assertEqual(sentinel.read_bytes(), b'keep cached build')

    def test_fresh_and_explicit_target_are_mutually_exclusive(self):
        self.assert_rejected_before_execution('--fresh', '--target-dir', str(self.directory/'target'))

    def test_nonterminal_run_preserves_outputs_and_does_not_publish_snapshots(self):
        self.active = {12345}
        status, _, report, _ = self.invoke('--fresh', '--release')
        self.assertNotEqual(status, 0)
        self.assertFalse(report['success'])
        self.assertFalse(report['terminal'])
        self.assertEqual(report['active_processes'], [12345])
        self.assertEqual(report['shared_libraries'], {})
        target = Path(report['target'])
        self.assertEqual((target/'release'/validate.library_name()).read_bytes(), self.library_bytes)
        self.assertTrue((target/'debug/incremental/fixture.o').is_file())


if __name__ == '__main__':
    unittest.main(verbosity=2)
