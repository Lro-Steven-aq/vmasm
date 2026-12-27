#ifndef VM_NATIVE_H
#define VM_NATIVE_H

#include <stddef.h>
#include <stdint.h>

typedef struct VmMemory VmMemory;

#define VM_VALUE_INTEGER 0
#define VM_VALUE_FLOAT 1
#define VM_VALUE_CHARACTER 2
#define VM_VALUE_POINTER 3

typedef struct VmValue {
    uint8_t tag;
    int32_t integer;
    double float_value;
    uint8_t character;
    size_t pointer;
} VmValue;

typedef struct VmApi {
    /* Existing ABI fields: keep these first. */
    int32_t (*push_integer)(VmMemory *memory, int32_t value);
    int32_t (*push_float)(VmMemory *memory, double value);
    int32_t (*push_character)(VmMemory *memory, uint8_t value);
    int32_t (*push_pointer)(VmMemory *memory, size_t value);
    int32_t (*pop_integer)(VmMemory *memory, int32_t *out);
    int32_t (*pop_float)(VmMemory *memory, double *out);

    /* Extended Memory API. */
    int32_t (*pop_character)(VmMemory *memory, uint8_t *out);
    int32_t (*pop_pointer)(VmMemory *memory, size_t *out);
    int32_t (*pop)(VmMemory *memory, VmValue *out);
    int32_t (*pop_or_default)(VmMemory *memory, VmValue *out);
    int32_t (*push_value)(VmMemory *memory, VmValue value);

    int32_t (*add)(VmMemory *memory);
    int32_t (*minus)(VmMemory *memory);
    int32_t (*multiply)(VmMemory *memory);
    int32_t (*divide)(VmMemory *memory);
    int32_t (*cmp)(VmMemory *memory);

    int32_t (*copy)(VmMemory *memory);
    int32_t (*clear)(VmMemory *memory);
    int32_t (*remove)(VmMemory *memory);
    int32_t (*swap)(VmMemory *memory);
    int32_t (*exit)(VmMemory *memory);
    int32_t (*none)(VmMemory *memory);

    int32_t (*store)(VmMemory *memory, size_t index);
    int32_t (*load)(VmMemory *memory, size_t index);
    int32_t (*storei)(VmMemory *memory);
    int32_t (*loadi)(VmMemory *memory);

    int32_t (*new_object)(
        VmMemory *memory,
        const char *type_name,
        const char *const *args,
        size_t arg_count
    );

    int32_t (*jump)(
        VmMemory *memory,
        size_t start_pc,
        size_t *pc
    );
    int32_t (*jumpiftrue)(
        VmMemory *memory,
        size_t start_pc,
        size_t *pc,
        uint8_t *jumped
    );

    size_t (*stack_len)(const VmMemory *memory);
    size_t (*heap_len)(const VmMemory *memory);

    VmMemory *(*new_memory)(void);
    void (*free_memory)(VmMemory *memory);

    /* Appended after the existing ABI fields. */
    int32_t (*free)(VmMemory *memory, size_t index);
    int32_t (*freei)(VmMemory *memory);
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
