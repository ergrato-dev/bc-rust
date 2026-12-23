// Lee la entrada estándar a trozos y muestra su hash FNV-1a.
#include "capstone_d.h"
#include <inttypes.h>
#include <stdio.h>

int main(void) {
  uint8_t buffer[4096];
  uint64_t hash = 0;
  size_t n;

  Hasher *hasher = hasher_new();
  while ((n = fread(buffer, 1, sizeof buffer, stdin)) > 0) {
    if (hasher_update(hasher, buffer, n) != HashStatus_Ok) {
      return 1;
    }
  }
  hasher_finish(hasher, &hash);
  hasher_free(hasher);

  printf("%016" PRIx64 "\n", hash);
  return 0;
}
