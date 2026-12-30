# Architecture


## Overview Crates

There are 5 crates in total: 
1. `vm_core` (define the types), 
2. `vm_compiler` (the compiler implementation), 
3. `vm_stdlib` (the standard library implementation), 
4. `vm_runtime` (the enter of the virtual machine), 
5. `vm_debugger` (the official debugger, not fully implemented yet)

## VM Core

This is the `core` of all the crates, which define the common and basic types.
<br/>Directory structure:

```tree
.
├── Cargo.toml
├── src
│   ├── constant_pool.rs
│   ├── control.rs
│   ├── error.rs
│   ├── instruction.rs
│   ├── lib.rs
│   ├── memory
│   │   ├── heap.rs
│   │   └── stack.rs
│   ├── memory.rs
│   ├── types
│   │   └── string.rs
│   ├── types.rs
│   └── value.rs
└── target/
```
<br/>
Modules:

1. `constant_pool`: provides `ConstantPool` and `Constant` for compiltime and runtime
2. `control`: provides `StartPc` for runtime, recorded in compiltime (in fact, it's `usize`)
3. `error`: provides `VirtualMachineError`, which includes the most common errors when the VM running
4. `instruction`: provides `Instruction`,which records the instruction kind.
5. `memory`: provides `Memory`, `HeapMemory` and `StackMemory` (`StackMemory` and `HeapMemory` serve for `Memory`). It provides Memory ability for the VM.
6. `types`: the heap type and heap value.
7. `value`: the stack value

### Memory module
This module is more important. Of cause, it's the core of optimization.

#### Stack Memory
It's a `Vec<Instruction>` in fact. (now there is `impl Deref/DerefMut for StackMemory`).

#### Heap Memory
It's composed by `Vec<HeapValue>` and `free_list: Set`.<br/>

##### Allocate & Free
Allocation: look up the `free_list`, try to get the least available index in `free_list`.
If failed, return the length of the vector, and push a `Default::default()` (`HeapValue` has implemented `Default`) inside.<br/>
We use `the least`, because the index should be easy to be evaluated. As a result, it shouldn't change that which index should be return. <br/>
The index allocated but not initialized is marked `Uninitialized`, you must set the value before you use. Otherwise, there will panic with `Uninitialized Error`. <br/>

Free: mark the index as `Freed`, then add it to `free_list` (remove it logically).
`free` do not remove it from the vector, otherwise, when we `allocate` in the next time, the length (or the slot) is NOT available.<br/>
The value freed but not allocated is marked as `Freed`, before you use it please allocate it. Otherwise, there will panic with `Use After Free Error`.

## VM Compiler

This crate implements a compiler, from `Vec<Instruction>` to `bytes` and from `bytes` to `Vec<Instruction>`.
It provides `compile` and `load` function.<br/>
Directory structure:
```tree
.
├── Cargo.toml
└── src
    ├── compiler
    │   └── instr.rs
    ├── compiler.rs
    ├── lib.rs
    ├── parser
    │   └── utils.rs
    └── parser.rs
```
<br/>
Modules:

1. `compiler`: implements how to map instructions to bytes and how to map bytes to instructions
2. `parser`: implements how to parse a string as instructions

### Compile function
It transfer Instruction stream to bytes, depending on `compiler::instr` module (especially `instr::instructions_to_bytes`).
```rust
pub fn compile(
    instructions: Vec<Instruction>,
    constant_pool: ConstantPool,
) -> Result<Vec<u8>> {
    instr::instructions_to_bytes(instructions, &constant_pool)
}
```
Constant pool is also need to save the constants that exist as `Instruction`'s argument(s).

### Load function
It will load bytes (or `&[u8]`) as available instructions, also depending on `compiler::instr` module (especially `instr::instructions_from_bytes`).
```rust
pub fn load(bytes: &[u8]) -> Result<(Vec<Instruction>, ConstantPool)> {
    instr::instructions_from_bytes(bytes)
}
```

---

### How to use the two functions? 
```rust
let (instructions, constant_pool) = parser::parse(/* your code here. */r#"
new string H
copy
copy
push cA
swap
call std/string/push_char
call print
freei

# newline
push 10
call print_char

"#).unwrap();
let bytes = compile(instructions, constant_pool).unwrap();
assert_eq!(instructions, load(bytes).unwrap().0)
```

## VM Stdlib
This crate implements the standard library for the VM, which allow your program use some basic functions.<br/>
Directory structure:
```tree
.
├── Cargo.toml
└── src
    ├── lib.rs
    ├── registry
    │   ├── capi.rs
    │   └── native.rs
    ├── registry.rs
    ├── stdlib
    │   ├── fs.rs
    │   ├── math.rs
    │   ├── none.rs
    │   ├── stdio.rs
    │   ├── string.rs
    │   ├── time.rs
    │   └── types.rs
    ├── stdlib.rs
    └── utils.rs
```
<br/>
Modules:

1. `registry`: provides the way to register the functions in the stdlib and the C API.
2. `stdlib`: use the register functions in `registry` to implement some basic functions (`fs`, `math`, `stdio`, `string`, `time` and `types`)
3. `utils`: provides utilities to operate with the memory (get/set the value from memory).


## VM Runtime
This is the enter of the whole VM.<br/>
Directory structure:
```tree
.
├── Cargo.toml
└── src
    ├── builtin.rs
    ├── command_line
    │   └── utils.rs
    ├── command_line.rs
    ├── lib.rs
    ├── main.rs
    └── program.rs
```
<br/>
Modules:

1. `command_line`: provide the ability of parsing command line.
2. `builtin`: wrap the `vm_stdlib` (including `native c library`) as a Function struct.
3. `program`: the instance of the VM, `Program`.

## VM Debugger
It depends on the `core`,`compiler`, `runtime` and `stdlib` crates.<br/>
Provides Basic ability of taking a peek of memory and see what will each `instruction` do.<br/>
Its target is executable binary.


## Tests
To run tests:
```shell
 $ cargo test && python3 scripts/run_tests.py
```
The `cargo test` runs the unit tests embedded in the source code; 
The `python3` runs the tests focus on the input & output, 
checking if the output is expected.

In the tests, we find the loading of the `native` library seems to be slow than `user's functions` and `builtin functions`.

If you wanna use C API to write a library, please use [`vm_api/vm_native.h`](../vm_api/include/vm_native.h) header file.
Then you should implement `int32_t vm_register_all` function, and compile it as `cdylib`, see [example](../vm_native_lib_test/src/lib.c)
```c
int32_t vm_register_all(
    void *registry,
    VmRegisterCallback callback,
    const VmApi *api
);
```
Then, before you run the VM, please set the environment variable `VM_LIBRARY=${YOUR_LIBRARY_FILE}`


## Rustdoc and About-Licenses
If you wanna build docs and get some information about licenses, run this:
```shell
 $ python3 ./scripts/generate_rustdoc.py # or `cargo doc --workspace --no-deps`
 $ cargo install about
 $ python3 scripts/generate_THIRD_PARTY_LICENSE.py
 ```
Then, go to `target/doc` and open it in the browser to see it.