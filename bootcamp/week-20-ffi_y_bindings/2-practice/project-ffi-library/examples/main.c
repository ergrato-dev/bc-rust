/* Usa la librería desde C. Los comandos para compilarlo están en el README. */
#include <stdio.h>

#include "dataset.h"

int main(void) {
    DataSet *dataset = dataset_new("ventas");
    if (dataset == NULL) {
        return 1;
    }
    dataset_push(dataset, 10.0);
    dataset_push(dataset, 20.0);

    double mean;
    if (dataset_mean(dataset, &mean) == FfiError_Ok) {
        char *label = dataset_label(dataset);
        printf("%s: %zu valores, media %.1f\n", label, (size_t)dataset_len(dataset), mean);
        dataset_string_free(label); /* no free(): la memoria es de Rust */
    }

    dataset_free(dataset);
    return 0;
}
