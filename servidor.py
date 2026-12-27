#!/usr/bin/env python3
"""Servidor local. Os cabeçalhos COOP/COEP isolam a página, o que dá ao
performance.now() resolução de 5 µs no Chrome (sem eles, 100 µs).

Uso: servidor.py [porta] [endereço]. Use o endereço 0.0.0.0 para abrir o jogo
em um celular da mesma rede."""
import functools
import http.server
import os
import sys


class Tratador(http.server.SimpleHTTPRequestHandler):
    extensions_map = {
        **http.server.SimpleHTTPRequestHandler.extensions_map,
        ".wasm": "application/wasm",
    }

    def end_headers(self):
        self.send_header("Cross-Origin-Opener-Policy", "same-origin")
        self.send_header("Cross-Origin-Embedder-Policy", "require-corp")
        self.send_header("Cache-Control", "no-store")
        super().end_headers()


porta = int(sys.argv[1]) if len(sys.argv) > 1 else 8080
endereco = sys.argv[2] if len(sys.argv) > 2 else "127.0.0.1"
pasta = os.path.join(os.path.dirname(os.path.abspath(__file__)), "web")
print(f"Abra http://localhost:{porta}/")
http.server.ThreadingHTTPServer(
    (endereco, porta), functools.partial(Tratador, directory=pasta)
).serve_forever()
