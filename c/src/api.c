// Funções exportadas para o JavaScript. Documentadas em API.md.
//
// Só este arquivo depende do WASM; os outros também compilam nativos.
#include <stddef.h>

#include "desenho.h"
#include "simulacao.h"
#include "visual.h"

#define EXPORTAR(nome) __attribute__((export_name(#nome))) nome
#define BYTES_POR_PAGINA 65536u

static Jogo jogo;
static Visual visual;
static bool visual_ligado;
static uint32_t buffer[LARGURA * ALTURA];
static uint8_t *arquivo;
static uint32_t bytes_arquivo;

// modo 0 = jogo; qualquer outro valor = teste com `quantidade` zumbis.
void EXPORTAR(iniciar)(uint32_t semente, uint32_t modo, uint32_t quantidade) {
    jogo_iniciar(&jogo, semente, modo == 0 ? MODO_JOGO : MODO_TESTE, quantidade);
    if (visual_ligado) visual_reiniciar(&visual);
}

void EXPORTAR(atualizar)(uint32_t entrada) { jogo_atualizar(&jogo, entrada); }

void EXPORTAR(desenhar)(void) {
    if (visual_ligado) {
        visual_desenhar(&visual, &jogo, buffer);
    } else {
        desenhar_quadrados(&jogo, buffer);
    }
}

// Reserva espaço para o JavaScript copiar o arquivo arte.bin. É a única memória
// pedida durante a execução. Ela nunca é devolvida, porque a arte é usada no
// próprio lugar; a página chama esta função uma vez só.
uint8_t *EXPORTAR(reservar_arte)(uint32_t bytes) {
    const uint32_t paginas = bytes / BYTES_POR_PAGINA + 1;
    const size_t primeira = __builtin_wasm_memory_grow(0, paginas);
    if (primeira == SIZE_MAX) __builtin_trap();
    arquivo = (uint8_t *)(primeira * BYTES_POR_PAGINA);
    bytes_arquivo = bytes;
    return arquivo;
}

// Lê a arte copiada e liga o visual sombrio. Devolve 1 se deu certo; senão 0, e
// o desenho continua com quadrados.
uint32_t EXPORTAR(usar_arte)(void) {
    visual_ligado = arquivo != NULL && visual_iniciar(&visual, arquivo, bytes_arquivo);
    arquivo = NULL;
    return visual_ligado;
}

// Avança as animações; chamar uma vez depois de cada atualizar(). Com quadrados,
// não faz nada.
void EXPORTAR(animar)(void) {
    if (visual_ligado) visual_animar(&visual, &jogo);
}

const uint32_t *EXPORTAR(ponteiro_buffer)(void) { return buffer; }

int32_t EXPORTAR(vida)(void) { return jogo.vida; }

uint32_t EXPORTAR(pontuacao)(void) { return jogo.pontos; }

// 0 = jogando; 1 = fim de jogo.
uint32_t EXPORTAR(estado)(void) { return jogo.fim; }

uint32_t EXPORTAR(passos)(void) { return jogo.passos; }

uint32_t EXPORTAR(onda)(void) { return jogo_onda(&jogo); }

uint32_t EXPORTAR(quantidade_zumbis)(void) { return jogo.total_zumbis; }

uint32_t EXPORTAR(hash_estado)(void) { return jogo_hash(&jogo); }
