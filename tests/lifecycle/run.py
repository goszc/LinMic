#!/usr/bin/env python3
"""Isolated daemon lifecycle checks: graceful SIGTERM and PipeWire loss recovery.

Uses a private nested PipeWire server, private config/data/runtime directories and
random ports. It never touches the real user session, configuration or LinMic node."""
import json
import os
import pathlib
import signal
import socket
import subprocess
import tempfile
import time

ROOT = pathlib.Path(__file__).resolve().parents[2]
BIN = ROOT / 'target' / os.environ.get('LINMIC_BUILD', 'debug')


def main():
    with tempfile.TemporaryDirectory(prefix='linmic-lifecycle-') as tmp:
        temp = pathlib.Path(tmp)
        for directory in ('config', 'data', 'run'):
            (temp / directory).mkdir(mode=0o700)
        env = dict(os.environ)
        env['XDG_CONFIG_HOME'] = str(temp / 'config')
        env['XDG_DATA_HOME'] = str(temp / 'data')
        env['XDG_RUNTIME_DIR'] = str(temp / 'run')
        env['PIPEWIRE_RUNTIME_DIR'] = str(temp / 'run')
        config = temp / 'config' / 'linmic'
        config.mkdir()
        with socket.socket() as s:
            s.bind(('127.0.0.1', 0))
            control = s.getsockname()[1]
        with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as s:
            s.bind(('127.0.0.1', 0))
            audio = s.getsockname()[1]
        node = 'linmic_lifecycle_' + str(os.getpid())
        (config / 'config.toml').write_text(
            '[network]\nbind="127.0.0.1"\n'
            f'control_port={control}\naudio_port={audio}\n'
            f'[pipewire]\nnode_name="{node}"\nnode_description="LinMic lifecycle test"\n'
            '[discovery]\nenabled=false\n'
        )
        socket_path = temp / 'run' / 'linmic' / 'linmic.sock'
        pipewire_log = temp / 'pipewire.log'
        daemon_log = temp / 'daemon.log'
        state = {'pipewire': None, 'daemon': None}

        def pause(proc, sig=signal.SIGTERM, timeout=5):
            if proc is not None and proc.poll() is None:
                proc.send_signal(sig)
                try:
                    proc.wait(timeout=timeout)
                except subprocess.TimeoutExpired:
                    proc.kill()
                    proc.wait()

        def start_pipewire():
            log = pipewire_log.open('a')
            proc = subprocess.Popen(['pipewire'], env=env, stdout=log, stderr=log)
            state['pipewire'] = proc
            until = time.monotonic() + 5
            while time.monotonic() < until:
                if (temp / 'run' / 'pipewire-0').exists():
                    return
                if proc.poll() is not None:
                    break
                time.sleep(0.05)
            raise AssertionError('nested PipeWire did not start')

        def start_daemon():
            log = daemon_log.open('a')
            proc = subprocess.Popen([str(BIN / 'linmicd')], env=env, stdout=log, stderr=log)
            state['daemon'] = proc
            until = time.monotonic() + 6
            while time.monotonic() < until:
                if socket_path.exists():
                    try:
                        out = subprocess.check_output(
                            [str(BIN / 'linmic'), 'status', '--json'],
                            env=env, stderr=subprocess.DEVNULL)
                        if json.loads(out)['pipewire_connected']:
                            return proc
                    except (subprocess.SubprocessError, json.JSONDecodeError):
                        pass
                if proc.poll() is not None:
                    break
                time.sleep(0.05)
            raise AssertionError('daemon did not connect to nested PipeWire')

        try:
            # 1. SIGTERM must exit cleanly and remove the private IPC socket.
            start_pipewire()
            daemon = start_daemon()
            daemon.send_signal(signal.SIGTERM)
            code = daemon.wait(timeout=8)
            assert code == 0, f'SIGTERM exit code {code}'
            assert not socket_path.exists(), 'IPC socket left behind after SIGTERM'

            # 2. Losing PipeWire must make the daemon exit non-zero so the
            #    service manager restarts it; a fresh start must reconnect.
            daemon = start_daemon()
            pause(state['pipewire'])
            code = daemon.wait(timeout=15)
            assert code != 0, f'daemon kept running (exit {code}) after PipeWire loss'
            assert not socket_path.exists(), 'IPC socket left behind after PipeWire loss'
            start_pipewire()
            daemon = start_daemon()
            daemon.send_signal(signal.SIGTERM)
            assert daemon.wait(timeout=8) == 0
            result = {
                'passed': True,
                'checks': [
                    'SIGTERM graceful exit and socket cleanup',
                    'PipeWire loss exits non-zero for service restart',
                    'fresh daemon reconnects to restarted PipeWire',
                ],
            }
            (ROOT / 'artifacts').mkdir(exist_ok=True)
            (ROOT / 'artifacts' / 'lifecycle.json').write_text(
                json.dumps(result, indent=2) + '\n')
            print(json.dumps(result, indent=2))
        except Exception:
            print('--- daemon.log ---')
            print(daemon_log.read_text() if daemon_log.exists() else '(missing)')
            print('--- pipewire.log ---')
            print(pipewire_log.read_text() if pipewire_log.exists() else '(missing)')
            raise
        finally:
            pause(state['daemon'], signal.SIGKILL, 2)
            pause(state['pipewire'], signal.SIGKILL, 2)


if __name__ == '__main__':
    main()
