# VM ASM, A Virtual Machine and its IR(asm-like)

## What's it?

It's a Virtual Machine & asm-like IR.

you can write source file(`.vmasm`) and compile it as binary IR code file(`.ir`), then run it!

## Toolchain
If you wanna use this project, you are suggested installing `rust` toolchain.<br/>
If you do not want to download and install the version 1.98.1,
and you are SURE the compilation can pass, you can remove file:`rust-toolchain.toml`.<br/>
Because it's prepared for the developers, NOT users.

## Getting Start
You can see what instructions it support(`file:instruction.rs`) and functions.<br/>
Each instance of program can be regarded as a `function`.<br/>
Run tests:

```shell
 $ cargo test # run unit tests first.
 $ python3 ./scripts/run_tests.py
 $ # also you can `chmod +x ./scripts/run_tests.py`
 $ # then run `./scripts/run_tests.py`
```

### Command Line
It accepts subcommands.
- run(also exec/interpret) -> run a source file or a binary IR file.
- compile -> from source to binary IR file.
- debug -> after each instruction, it will print its memory.
- interact -> in `debug` mode, frindlly to debug.(in version 1.12.0, there is a bug.)

```shell
 $ vm_runtime compile examples/calc.vmasm -o ./calc.ir
 $ vm_runtime run ./calc.ir
 $ vm_runtime run examples/calc.vmasm
 $ vm_runtime debug examples/calc.vmasm
 $ vm_runtime interact
```
### Hello world

In the latter version(after `v1.10`), we suggest you use string object and build it from literal value

```IR
new string Hello world
call print
```

If you use the version before `v1.10`, maybe you have to `push` chars and `call print`/`call print_char`.
<br/>If you wanna see the example of these version, please goes to `examples/hello.vmasm`

### Functions

A `.vmasm` file or `.ir` file in `lib/` can be regarded as a function, we can call it using `call <function_name>`. The recover method will try to find it.

## Documents
If you wanna see document comments, go to target/doc

## TODO

- [ ]  Debugger of vmasm.
- [ ]  Security of function check and optimization.
- [ ]  More documents.

## Crates

1. `vm_core`: defines basic types.
2. `vm_stdlib`: includes the whole stdlib for it, for example: std/string/*, std/type/as_*, std/fs/*
3. `vm_compiler`: the compiler api provider.
4. `vm_runtime`: the executable crate and lib crate, commandline.
5. `vm_debugger`: hasn't finished, the offical debugger, depending on public apis of the crates above.
   Note: vm_api is the C Api layer(a single header file), not a Rust crate.
   Note: vm_native_lib_test is a simple xmake project to tests the capbility to load C Lib, as a result, it's not a Rust crate.
## Rustdoc
To generate rustdoc, please run:
```shell
 $ cargo doc --workspace --no-deps
```
then, it will generate the whole docs in target/doc
## License

We use MIT License, you can use it for free.<br/>
To Generate THIRD_PARTY_LICENSE.HTML, please run:
```shell
 $ python3 scripts/generate_THIRD_PARTY_LICENSE.py
```
it depends on the stdand library only.<br/>
Note: We will NOT take any responsibility the unexpected result.
