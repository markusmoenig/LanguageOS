// SPDX-License-Identifier: MPL-2.0
#include <stdint.h>
#include <stdbool.h>
void * _Nullable los_create(void * _Nonnull layer, float width, float height);
void los_destroy(void * _Nonnull pad);
void los_save(void * _Nonnull pad);
bool los_frame(void * _Nonnull pad, uint32_t width, uint32_t height, float scale);
// Pointer phases: hover, down, release, scroll, cancel, drag.
int32_t los_pointer(void * _Nonnull pad, int32_t phase, float x, float y, float dy);
bool los_keyboard(void * _Nonnull pad);
// Text, escape, marked text, paste, copy.
void los_input(void * _Nonnull pad, int32_t kind, const char * _Nonnull text);
void los_file(void * _Nonnull pad, int32_t kind, const char * _Nonnull path);
