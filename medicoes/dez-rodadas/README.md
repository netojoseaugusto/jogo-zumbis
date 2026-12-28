# Dez rodadas, 2026-12-28

Rust, C, Blood e JavaScript, sem SIMD, no visual sombrio, com 1.000 e 10.000 zumbis. Cada medição usou
um navegador novo, 300 passos de aquecimento e 3.600 medidos, com a ordem sorteada em cada rodada.
O número de rodadas foi definido antes de medir. A primeira rodada foi refeita, porque coincidiu com
outro trabalho na mesma máquina; a decisão veio antes de ver os resultados finais.

Os arquivos guardam o tempo de cada passo: `a` é `atualizar` e `d` é `animar` mais `desenhar`, em ms.

```sh
python3 medicoes/dez-rodadas/analisar.py
```

Medidor: [../criticas/medir_variantes.mjs](../criticas/medir_variantes.mjs).
