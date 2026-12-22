# VM IR tests

Run all normal and error tests:

```bash
python3 scripts/run_tests.py
```

The runner builds the VM with `cargo build`, runs each `.vmasm` file through
`target/debug/vm_runtime`, compares stdout, and checks error cases for a non-zero exit
code plus the expected `Error: ...` message. It does not use a shell script.

## Normal tests

These scripts cover the currently implemented heap type system:

- `NEW string` allocation
- `std/string/push`, `std/string/length`, `std/string/concat`
- string printing
- heap `STORE` / `LOAD` with object pointers
- dynamic function loading (`CALL newstring`)
- external `.vmasm` functions are compiled to `.ir` before execution

Note: the `typedef` runtime (`TYPEDEF` / `ENDTYPEDEF` and the typedef registry)
lives on the `unstable-types` branch and is intentionally not merged into the
stable branch. These tests target the stable `NEW string` + `std/string/*`
implementation only.

## External function IR

`08_external_function_compiles_ir.vmasm` calls `lib/test_ir_compile.vmasm`.
The runner deletes `lib/test_ir_compile.ir` first, then checks that the
function is compiled to `lib/test_ir_compile.ir` before it produces output.

## Error tests

The error cases live in `tests/errors/`:

- `01_empty_stack.vmasm` → `EmptyStack`
- `02_zero_division.vmasm` → `ZeroDivision`
- `03_heap_out_of_index.vmasm` → `HeapOutOfIndex(999)`

## Free tests
14th, 15th in tests/

## Label tests
The label tests live in `tests/`:

- `16_label_only.vmasm` — label on its own line
- `17_label_same_line.vmasm` — `label: instruction` on the same line
- `18_label_after_instruction.vmasm` — label after an instruction, with jumps