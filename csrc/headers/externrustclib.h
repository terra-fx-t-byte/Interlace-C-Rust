#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif
// functions from your Rust library
char* process_cstring(const char* input);
void free_cstring(char* ptr);
int cmultiply(int a, int b);


#ifdef __cplusplus
}
#endif