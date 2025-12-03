#include <stdio.h>
#include <stdlib.h>
#include "./headers/externrustclib.h"

int main() {
    char* randomstring = "gcc vs clang epic";
    char* other = process_cstring(randomstring);
    printf("[ from C ]: %s\n", other);
    free_cstring(other);
    int32_t newint = cmultiply(25, 52);
    printf("%d", newint);
}