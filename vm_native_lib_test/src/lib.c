#include "vm_native.h"

static int32_t native_hello(VmMemory *memory, const VmApi *api) {
    return api->push_integer(memory, 42);
}

static int32_t native_double(VmMemory *memory, const VmApi *api) {
    int32_t value = 0;
    int32_t code = api->pop_integer(memory, &value);
    if (code != 0) {
        return code;
    }
    return api->push_integer(memory, value * 2);
}

int32_t vm_register_all(
    void *registry,
    VmRegisterCallback callback,
    const VmApi *api
) {
    (void)api;
    callback(registry, "native_hello", native_hello);
    callback(registry, "native_double", native_double);
    return 0;
}
