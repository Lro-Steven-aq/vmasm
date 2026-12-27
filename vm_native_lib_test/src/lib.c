#include <vm_native.h>

static int32_t native_hello(VmMemory *memory, const VmApi *api) {
    return api->push_integer(memory, 42);
}

static int32_t native_increment(VmMemory *memory, const VmApi *api) {
    VmValue value;
    if (api->pop(memory, &value) != 0) {
        return 1;
    }
    if (value.tag != VM_VALUE_INTEGER) {
        return 2;
    }
    value.integer += 1;
    return api->push_value(memory, value);
}

static int32_t native_stack_len(VmMemory *memory, const VmApi *api) {
    return api->push_integer(memory, (int32_t)api->stack_len(memory));
}

static int32_t native_new_string(VmMemory *memory, const VmApi *api) {
    const char *args[] = {"hello"};
    return api->new_object(memory, "string", args, 1);
}

static int32_t native_add(VmMemory *memory, const VmApi *api) {
    return api->add(memory);
}

static int32_t native_double(VmMemory *memory, const VmApi *api) {
    int32_t value = 0;
    int32_t code = api->pop_integer(memory, &value);
    if (code != 0) {
        return code;
    }
    return api->push_integer(memory, value * 2);
}

static int32_t native_free_reuse(VmMemory *memory, const VmApi *api) {
    const char *old_args[] = {"old"};
    if (api->new_object(memory, "string", old_args, 1) != 0) {
        return 1;
    }
    size_t index = 0;
    if (api->pop_pointer(memory, &index) != 0) {
        return 2;
    }
    if (api->free(memory, index) != 0) {
        return 3;
    }
    const char *new_args[] = {"new"};
    return api->new_object(memory, "string", new_args, 1);
}

static int32_t native_freei_reuse(VmMemory *memory, const VmApi *api) {
    const char *old_args[] = {"old"};
    if (api->new_object(memory, "string", old_args, 1) != 0) {
        return 1;
    }
    if (api->freei(memory) != 0) {
        return 2;
    }
    const char *new_args[] = {"newi"};
    return api->new_object(memory, "string", new_args, 1);
}

int32_t vm_register_all(
    void *registry,
    VmRegisterCallback callback,
    const VmApi *api
) {
    (void)api;
    callback(registry, "native_hello", native_hello);
    callback(registry, "native_add", native_add);
    callback(registry, "native_increment", native_increment);
    callback(registry, "native_stack_len", native_stack_len);
    callback(registry, "native_new_string", native_new_string);
    callback(registry, "native_double", native_double);
    callback(registry, "native_free_reuse", native_free_reuse);
    callback(registry, "native_freei_reuse", native_freei_reuse);
    return 0;
}
