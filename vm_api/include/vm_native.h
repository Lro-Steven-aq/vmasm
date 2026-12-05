#ifndef VM_NATIVE_H
#define VM_NATIVE_H

#include <stddef.h>
#include <stdint.h>

typedef struct VmMemory VmMemory;

typedef struct VmApi {
    int32_t (*push_integer)(VmMemory *memory, int32_t value);
    int32_t (*push_float)(VmMemory *memory, double value);
    int32_t (*push_character)(VmMemory *memory, uint8_t value);
    int32_t (*push_pointer)(VmMemory *memory, size_t value);
    int32_t (*pop_integer)(VmMemory *memory, int32_t *out);
    int32_t (*pop_float)(VmMemory *memory, double *out);
} VmApi;

typedef int32_t (*VmNativeFn)(VmMemory *memory, const VmApi *api);
typedef void (*VmRegisterCallback)(
    void *registry,
    const char *name,
    VmNativeFn function
);

int32_t vm_register_all(
    void *registry,
    VmRegisterCallback callback,
    const VmApi *api
);

#endif
