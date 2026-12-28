# Site do jogo

Página que explica a comparação e deixa jogar as quatro versões. São arquivos estáticos,
então qualquer hospedagem simples serve.

```sh
site/montar.sh                                    # monta build/site
python3 -m http.server 8000 -d build/site         # abra http://localhost:8000/
```

Em outro endereço, rode `ENDERECO=https://exemplo.com site/montar.sh`, para que a prévia do
link nas redes sociais aponte para o lugar certo.

## Publicar no GitHub Pages

O workflow `site.yml` só roda quando alguém o inicia; nenhum push publica o site.

1. Em **Settings > Pages**, escolha **GitHub Actions** em *Source*. Em repositório privado,
   isso exige um plano pago do GitHub.
2. Em **Actions > Publicar o site**, clique em **Run workflow**. Se falhar, inicie outra execução.

O site fica público mesmo que o repositório seja privado.

Os números da página vêm de [COMPARACAO.md](../COMPARACAO.md). Se ele mudar, atualize a página.
