"""Özel düello: SSH sunucusunda oda aç veya yerel tünelden bağlan."""
import argparse
import getpass
import os
from pathlib import Path
import secrets
import socket
import subprocess
import sys
import time


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("action", choices=["aç", "katıl"])
    cli.add_argument("host", nargs="?", help="SSH hedefi (ör. oyuncu@sunucu)")
    cli.add_argument("--port", type=int, default=7878)
    cli.add_argument("--game", type=Path, default=Path(__file__).resolve().parents[1] / "target/release/eternal-war")
    args = cli.parse_args()
    if not 1024 <= args.port <= 65535:
        cli.error("Oda numarası 1024–65535 arasında olmalı.")
    exe = args.game.resolve()
    if not exe.is_file():
        cli.error("Oyun bulunamadı. --game ile çalıştırılabilir dosyayı belirt.")
    env = {k: v for k, v in os.environ.items() if k not in
           ("EW_LISTEN", "EW_CONNECT", "EW_INVITE", "EW_GOLD", "EW_RED", "EW_VIEW")}
    room = f"127.0.0.1:{args.port}"
    if args.action == "aç":
        for label, key in [("Göksel Ordu", "EW_GOLD"), ("İsyan", "EW_RED"), ("Seyirci", "EW_VIEW")]:
            env[key] = secrets.token_urlsafe(18)
            print(f"{label}: {env[key]}", flush=True)
        env["EW_LISTEN"] = room
        os.execve(exe, [str(exe)], env)
    if not args.host or args.host.startswith("-") or any(c.isspace() for c in args.host):
        cli.error("SSH hedefi gerekli.")
    env["EW_INVITE"] = getpass.getpass("Davet kodu: ").strip()
    env["EW_NOSAVE"] = "1"
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        address = sock.getsockname()
    local = f"127.0.0.1:{address[1]}"
    env["EW_CONNECT"] = local
    command = ["ssh", "-N", "-o", "ExitOnForwardFailure=yes", "-o", "ServerAliveInterval=15",
               "-L", f"{local}:{room}", args.host]
    with subprocess.Popen(command) as tunnel:
        try:
            deadline = time.monotonic() + 60
            while tunnel.poll() is None and time.monotonic() < deadline:
                try:
                    with socket.create_connection(address, timeout=1):
                        return subprocess.call([exe], env=env)
                except ConnectionRefusedError:
                    time.sleep(0.15)
            cli.error("SSH tüneli kurulamadı.")
        finally:
            tunnel.terminate()


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stderr.reconfigure(encoding="utf-8")
    raise SystemExit(main())
