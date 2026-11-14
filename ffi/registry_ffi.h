#ifndef REGISTRY_FFI_H
#define REGISTRY_FFI_H

#pragma once

#include <stdarg.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

/**
 * Run one method. Returns the JSON reply or an `error: ...` string.
 *
 * # Safety
 * `method` and `json` must each be null or a valid NUL-terminated string. `json` may be null (no
 * arguments). The result is null only when allocation fails, and must be passed to [`lpr_free`].
 */
char *lpr_call(const char *method, const char *json);

/**
 * Release a string returned by [`lpr_call`]. Null is accepted and ignored.
 *
 * # Safety
 * `s` must be null or a pointer returned by `lpr_call` that has not been freed yet.
 */
void lpr_free(char *s);

#endif  /* REGISTRY_FFI_H */
