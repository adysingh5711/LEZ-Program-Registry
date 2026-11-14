/* Load the built library with the real dynamic linker (RTLD_NOW binds every symbol up front),
 * then call it once: getConfig must answer JSON, an unknown method must answer "error: ".
 * Build and run: cc -o dl ffi/tests/dlopen_check.c -ldl && ./dl target/release/libregistry_ffi.so */
#include <dlfcn.h>
#include <stdio.h>
#include <string.h>

typedef char *(*call_fn)(const char *, const char *);
typedef void (*free_fn)(char *);

int main(int argc, char **argv)
{
    if (argc != 2) {
        fprintf(stderr, "usage: dlopen_check <path-to-libregistry_ffi>\n");
        return 2;
    }
    void *h = dlopen(argv[1], RTLD_NOW | RTLD_LOCAL);
    if (!h) {
        fprintf(stderr, "dlopen(RTLD_NOW) failed: %s\n", dlerror());
        return 1;
    }
    call_fn call = (call_fn)dlsym(h, "lpr_call");
    free_fn release = (free_fn)dlsym(h, "lpr_free");
    if (!call || !release) {
        fprintf(stderr, "lpr_call or lpr_free is not exported\n");
        return 1;
    }
    char *cfg = call("getConfig", "{}");
    char *bad = call("nope", "{}");
    int ok = cfg && bad && cfg[0] == '{' && strncmp(bad, "error: ", 7) == 0;
    printf("getConfig: %.60s...\nnope: %s\n", cfg ? cfg : "(null)", bad ? bad : "(null)");
    release(cfg);
    release(bad);
    printf(ok ? "dlopen check ok\n" : "dlopen check FAILED\n");
    return ok ? 0 : 1;
}
