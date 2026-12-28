// Regras do jogo. Um passo equivale a 1/60 s; velocidades em pixels por passo.
#ifndef SIMULACAO_H
#define SIMULACAO_H

#include <stdbool.h>
#include <stdint.h>

#include "aleatorio.h"
#include "grade.h"

#define VELOCIDADE_JOGADOR 2.5f
#define DIAGONAL 0.70710677f
#define VIDA_INICIAL 100

#define VELOCIDADE_ZUMBI 1.5f
#define DIAMETRO_ZUMBI 16.0f
// Fração da sobreposição corrigida por zumbi e por vizinho em cada passo.
#define FORCA_EMPURRAO 0.25f
// Limite do empurrão em cada eixo por passo.
#define EMPURRAO_MAXIMO 4.0f
// Um vizinho à frente mais perto que isto impede o zumbi de andar.
#define DISTANCIA_BLOQUEIO 14.0f
// O zumbi para de andar a esta distância do jogador.
#define DISTANCIA_PARADA 16.0f

#define DISTANCIA_CONTATO 18.0f
#define DANO_CONTATO 10
#define PASSOS_INVULNERAVEL 30

#define ALCANCE_ARMA 320.0f
#define PASSOS_RECARGA 10
#define VELOCIDADE_TIRO 10.0f
#define PASSOS_TIRO 40
#define DISTANCIA_ACERTO 11.0f
#define PONTOS_POR_ZUMBI 10

#define PASSOS_POR_ONDA 1800
#define PASSOS_ENTRE_GRUPOS 30
#define MAXIMO_ZUMBIS_JOGO 5000
#define RAIO_MIN_JOGO 560
#define RAIO_MAX_JOGO 640
#define RAIO_MIN_TESTE 160

// Sai um tiro a cada PASSOS_RECARGA e cada um dura PASSOS_TIRO, então nunca há
// mais do que isto ao mesmo tempo. Cada tiro mata no máximo um zumbi.
#define MAXIMO_TIROS (PASSOS_TIRO / PASSOS_RECARGA)

enum { CIMA = 1, BAIXO = 2, ESQUERDA = 4, DIREITA = 8 };

typedef enum { MODO_JOGO = 0, MODO_TESTE = 1 } Modo;

typedef struct {
    float x, y, vx, vy;
    uint32_t passos;
} Tiro;

typedef struct {
    float x, y;
} Ponto;

// Todas as listas têm tamanho máximo conhecido, então a partida é um bloco só,
// sem alocação. Ocupa cerca de 2,7 MB: guarde em memória estática, não na pilha.
typedef struct {
    Modo modo;
    uint32_t passos;
    bool fim;
    int32_t vida;
    uint32_t pontos;
    uint32_t recarga;
    uint32_t invulneravel;
    float x, y;
    Pcg32 sorteio;
    int32_t raio_min, raio_max;
    uint32_t total_zumbis, total_tiros;
    // Índices (na lista antes da retirada) dos zumbis mortos no último passo.
    // Só o desenho usa este campo e `mira`; eles não entram no hash.
    uint32_t total_mortos;
    uint32_t mortos[MAXIMO_TIROS];
    // Direção do último disparo.
    Ponto mira;
    Tiro tiros[MAXIMO_TIROS];
    Zumbi zumbis[MAXIMO_ZUMBIS_TESTE];
    // Posições calculadas ao mover os zumbis, aplicadas só no final da fase.
    Ponto novas[MAXIMO_ZUMBIS_TESTE];
    Grade grade;
} Jogo;

typedef struct {
    // Soma dos empurrões recebidos, já limitada.
    float ex, ey;
    // Há alguém logo à frente. Quem está bloqueado espera em vez de andar;
    // sem isso, a pressão de milhares de zumbis comprimiria o centro.
    bool bloqueado;
} Vizinhos;

void jogo_iniciar(Jogo *jogo, uint32_t semente, Modo modo, uint32_t quantidade);

// Avança um passo. Não faz nada depois do fim de jogo.
void jogo_atualizar(Jogo *jogo, uint32_t entrada);

uint32_t jogo_onda(const Jogo *jogo);

// FNV-1a de 32 bits sobre todo o estado que influencia os próximos passos.
uint32_t jogo_hash(const Jogo *jogo);

// Examina os vizinhos sobrepostos ao zumbi `i`, que quer andar na direção
// (alvo_x, alvo_y).
Vizinhos examinar_vizinhos(const Grade *grade, const Zumbi *zumbis, uint32_t i,
                           float alvo_x, float alvo_y);

#endif
