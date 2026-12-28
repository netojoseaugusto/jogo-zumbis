// O pouco que o jogo usaria de math.h. São funções embutidas do Clang e do GCC,
// porque o WASM é compilado sem a biblioteca padrão de C.
#ifndef MATEMATICA_H
#define MATEMATICA_H

#include <stdint.h>

static inline float raiz(float v) { return __builtin_sqrtf(v); }
static inline float absoluto(float v) { return __builtin_fabsf(v); }
static inline int32_t piso(float v) { return (int32_t)__builtin_floorf(v); }

static inline float maior_f(float a, float b) { return a > b ? a : b; }
static inline float menor_f(float a, float b) { return a < b ? a : b; }
static inline int32_t maior(int32_t a, int32_t b) { return a > b ? a : b; }
static inline int32_t menor(int32_t a, int32_t b) { return a < b ? a : b; }
static inline uint32_t menor_u(uint32_t a, uint32_t b) { return a < b ? a : b; }

#endif
