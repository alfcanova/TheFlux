#include <stdint.h>

#ifdef _WIN32
__declspec(dllexport)
#endif
int64_t poly_ext_cube_plus(int64_t x, int64_t bias) {
    return (x * x * x) + bias;
}
