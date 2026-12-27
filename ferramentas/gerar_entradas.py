#!/usr/bin/env python3
"""Gera web/entradas.bin: um byte por passo, com os mesmos bits de atualizar().

O arquivo já vem gravado e é a referência; só rode isto se quiser trocá-lo, o
que muda todos os hashes do modo de teste.
"""
import os
import random

PASSOS = 3900  # 300 de aquecimento + 3.600 medidos
DIRECOES = [1, 2, 4, 8, 1 | 4, 1 | 8, 2 | 4, 2 | 8]

sorteio = random.Random(2026)
entradas = bytearray()
while len(entradas) < PASSOS:
    # Trechos de 0,25 a 1,5 s, com uma parada a cada cinco, em média.
    direcao = 0 if sorteio.random() < 0.2 else sorteio.choice(DIRECOES)
    entradas += bytes([direcao]) * sorteio.randint(15, 90)

destino = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../web/entradas.bin")
with open(destino, "wb") as arquivo:
    arquivo.write(entradas[:PASSOS])
