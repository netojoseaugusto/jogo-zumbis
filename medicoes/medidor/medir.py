#!/usr/bin/env python3
"""Mede as versões do jogo neste computador, uma por vez, em um Chrome sem janela.

Uso: medir.py PASTA_WEB SAIDA.jsonl [rodadas] [zumbis,zumbis,...]
Se for interrompido, rode de novo com a mesma saída: ele pula o que já mediu."""
import functools
import http.server
import json
import os
import queue
import random
import shutil
import subprocess
import sys
import tempfile
import threading

AQUI = os.path.dirname(os.path.abspath(__file__))
VERSOES = ["rust", "c", "blood", "javascript", "rust-simd", "c-simd", "blood-simd"]
resultados = queue.Queue()


class Tratador(http.server.SimpleHTTPRequestHandler):
    extensions_map = {**http.server.SimpleHTTPRequestHandler.extensions_map,
                      ".wasm": "application/wasm", ".js": "text/javascript"}

    def end_headers(self):
        # Isolam a página, o que dá ao relógio do Chrome resolução de 5 µs.
        self.send_header("Cross-Origin-Opener-Policy", "same-origin")
        self.send_header("Cross-Origin-Embedder-Policy", "require-corp")
        self.send_header("Cache-Control", "no-store")
        super().end_headers()

    def translate_path(self, caminho):
        nome = caminho.split("?")[0]
        if nome.startswith("/variantes/"):
            return os.path.join(AQUI, "variantes", os.path.basename(nome))
        return super().translate_path(caminho)

    def do_GET(self):
        nome = self.path.split("?")[0]
        if nome not in ("/", "/teste.js"):
            return super().do_GET()
        with open(os.path.join(self.directory, "index.html" if nome == "/" else "teste.js"),
                  encoding="utf-8") as f:
            texto = f.read()
        if nome == "/":
            tabela = {v: f"variantes/{v}.wasm" for v in VERSOES if v != "javascript"}
            tabela["javascript"] = "javascript/api.js"
            novo = texto.replace("const ARQUIVOS = {", "const ARQUIVOS = " + json.dumps(tabela)
                                 + ";\nconst ANTIGOS = {")
        else:
            marca = "const json = JSON.stringify(resultado, null, 2);"
            novo = texto.replace(marca, marca + '\n  fetch("/resultado", { method: "POST", body: json });')
        assert novo != texto, "a página mudou e o medidor precisa ser ajustado"
        corpo = novo.encode()
        self.send_response(200)
        self.send_header("Content-Type", "text/html" if nome == "/" else "text/javascript")
        self.send_header("Content-Length", str(len(corpo)))
        self.end_headers()
        self.wfile.write(corpo)

    def do_POST(self):
        resultados.put(json.loads(self.rfile.read(int(self.headers["Content-Length"]))))
        self.send_response(204)
        self.end_headers()

    def log_message(self, *_):
        pass


def ler(caminho):
    try:
        with open(caminho) as f:
            return f.read().strip()
    except OSError:
        return None


def medir(chrome, porta, versao, zumbis):
    perfil = tempfile.mkdtemp(prefix="medir-zumbis-")
    url = f"http://localhost:{porta}/?versao={versao}&bench={zumbis}&seed=42"
    navegador = subprocess.Popen(
        [chrome, "--headless=new", f"--user-data-dir={perfil}", "--no-first-run",
         "--disable-extensions", *os.environ.get("CHROME_OPCOES", "").split(), url],
        stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        return resultados.get(timeout=600)
    finally:
        navegador.terminate()
        navegador.wait(timeout=30)
        shutil.rmtree(perfil, ignore_errors=True)


def main():
    web, saida = os.path.abspath(sys.argv[1]), sys.argv[2]
    rodadas = int(sys.argv[3]) if len(sys.argv) > 3 else 2
    quantidades = [int(n) for n in (sys.argv[4] if len(sys.argv) > 4 else "10000,1000,50000").split(",")]
    nomes = ("google-chrome", "google-chrome-stable", "chromium", "chromium-browser")
    chrome = os.environ.get("CHROME") or next(filter(None, map(shutil.which, nomes)), None)
    if not chrome:
        sys.exit("Chrome não encontrado; informe o caminho na variável CHROME")
    feitos = set()
    if os.path.exists(saida):
        with open(saida) as f:
            feitos = {(j["rodada"], j["versao"], j["zumbis"]) for j in map(json.loads, f)}
    servidor = http.server.ThreadingHTTPServer(
        ("127.0.0.1", 0), functools.partial(Tratador, directory=web))
    threading.Thread(target=servidor.serve_forever, daemon=True).start()
    for rodada in range(1, rodadas + 1):
        for zumbis in quantidades:
            # Ordem sorteada, mas igual se a medição for retomada.
            for versao in random.Random(f"{rodada}-{zumbis}").sample(VERSOES, len(VERSOES)):
                if (rodada, versao, zumbis) in feitos:
                    continue
                r = medir(chrome, servidor.server_port, versao, zumbis)
                assert r["versao"] == versao and r["zumbis"] == zumbis, r
                r = {"rodada": rodada, **r, "carga": os.getloadavg()[0],
                     "na_tomada": ler("/sys/class/power_supply/AC0/online"),
                     "governador": ler("/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor")}
                with open(saida, "a") as f:
                    f.write(json.dumps(r) + "\n")
                print(rodada, zumbis, versao, r["atualizar_ms"], r["desenhar_ms"], flush=True)
    print("FIM", flush=True)


main()
