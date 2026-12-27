#!/usr/bin/env python3
"""Run the stable VM .vmasm regression tests."""

from pathlib import Path
import os
import shutil
import subprocess
import sys
import tempfile

SCRIPT_DIR = Path(__file__).resolve().parent
WORKSPACE = SCRIPT_DIR.parent
VM_CWD = WORKSPACE
TESTS_DIR = WORKSPACE / "tests"
VM = WORKSPACE / "target" / "debug" / "vm_runtime"

_lib_path = Path(os.environ.get("VM_LIB_PATH") or "lib")
LIB_DIR = _lib_path if _lib_path.is_absolute() else VM_CWD / _lib_path
if sys.platform == "win32":
    VM = VM.with_suffix(".exe")

NATIVE_TEST_DIR = WORKSPACE / "vm_native_lib_test"

NORMAL_TESTS = [
    ("tests/01_new_string_length.vmasm", "0"),
    ("tests/02_string_push_length.vmasm", "3"),
    ("tests/03_string_print.vmasm", "HELLO"),
    ("tests/04_string_concat_print.vmasm", "CDAB"),
    ("tests/05_string_concat_length.vmasm", "3"),
    ("tests/06_heap_store_load_pointer.vmasm", "Z"),
    ("tests/07_dynamic_newstring.vmasm", "0"),
]

MATH_TESTS = [
    ("tests/09_math_sqrt.vmasm", "3"),
    ("tests/10_math_pow.vmasm", "1024"),
    ("tests/11_math_gcd_lcm.vmasm", "6\n36"),
    ("tests/12_math_asin.vmasm", "1.5707963267948966"),
    ("tests/13_math_log_clamp.vmasm", "3\n3"),
]

ERROR_TESTS = [
    ("tests/errors/01_empty_stack.vmasm", "Error: EmptyStack"),
    ("tests/errors/02_zero_division.vmasm", "Error: ZeroDivision"),
    ("tests/errors/03_heap_out_of_index.vmasm", "Error: HeapOutOfIndex(999)"),
]

EXTERNAL_IR_TESTS = [
    ("tests/08_external_function_compiles_ir.vmasm", "A", "test_ir_compile.ir"),
]

NATIVE_TESTS = [
    ("vm_native_lib_test/tests/native_hello.vmasm", "42"),
    ("vm_native_lib_test/tests/native_double.vmasm", "42"),
    ("vm_native_lib_test/tests/native_both.vmasm", "42\n42"),
    ("vm_native_lib_test/tests/native_add.vmasm", "5"),
    ("vm_native_lib_test/tests/native_increment.vmasm", "42"),
    ("vm_native_lib_test/tests/native_stack_len.vmasm", "1"),
    ("vm_native_lib_test/tests/native_new_string.vmasm", "hello"),
    ("vm_native_lib_test/tests/native_free_reuse.vmasm", "new"),
    ("vm_native_lib_test/tests/native_freei_reuse.vmasm", "newi"),
]

NATIVE_MISSING_TEST = "vm_native_lib_test/tests/native_missing.vmasm"

FREE_TESTS = [
    # SOURCE                                EXPECTED                        IS_IT_ERROR_TEST
    ("tests/14_free_heap_memory_test.vmasm", "Hello, World!Hello, World!0", False),
    ("tests/15_free_indirectly_heap_memory.vmasm", "CD1232", False),
    ("tests/15.error.use_after_free.vmasm", "Use after free", True),
]

LABEL_TESTS = [
    ("tests/16_label_only.vmasm", "4"),
    ("tests/17_label_same_line.vmasm", "3"),
    ("tests/18_label_after_instruction.vmasm", "5"),
]

def build() -> bool:
    result = subprocess.run(
        ["cargo", "build", "--quiet", "--package", "vm_runtime"],
        cwd=WORKSPACE,
        capture_output=True,
        text=True,
    )
    if result.returncode != 0:
        print("build failed")
        print(result.stdout, end="")
        print(result.stderr, end="", file=sys.stderr)
        return False
    return True


def build_native_library() -> Path | None:
    try:
        result = subprocess.run(
            ["xmake", "-y"],
            cwd=NATIVE_TEST_DIR,
            capture_output=True,
            text=True,
        )
    except FileNotFoundError:
        print("xmake not found; cannot build the native C test library")
        return None

    if result.returncode != 0:
        print("native C test library build failed")
        print(result.stdout, end="")
        print(result.stderr, end="", file=sys.stderr)
        return None

    candidates = [
        path
        for path in (NATIVE_TEST_DIR / "build").rglob("*")
        if path.is_file()
        and path.suffix.lower() in {".so", ".dylib", ".dll"}
        and "vm_native_lib_test" in path.name
    ]
    if not candidates:
        print("native C test library was not found after build")
        return None

    return max(candidates, key=lambda path: path.stat().st_mtime)


def run_vm(
    relative_path: str,
    extra_env: dict[str, str] | None = None,
) -> subprocess.CompletedProcess:
    env = os.environ.copy() # get a writable copy.
    env["VM_LIB_PATH"] = str(LIB_DIR)
    if extra_env is not None:
        env.update(extra_env) # update particular env option(s)

    return subprocess.run(
        [str(VM), "run", str(WORKSPACE / relative_path)],
        cwd=VM_CWD,
        capture_output=True,
        text=True,
        env=env,
    )

# Run the tests normally.
def check_output(
    relative_path: str,
    expected: str,
    extra_env: dict[str, str] | None = None,
) -> bool:
    result = run_vm(relative_path, extra_env)
    actual = result.stdout.rstrip("\n")
    if result.returncode == 0 and actual == expected:
        print(f"PASS  {relative_path} -> {actual}")
        return True

    print(f"FAIL  {relative_path}")
    print(f"  expected: {expected!r}")
    print(f"  actual:   {actual!r} (exit {result.returncode})")
    if result.stderr:
        print(f"  stderr:   {result.stderr.strip()!r}")
    return False

# Run error tests.
def check_error(
    relative_path: str,
    expected: str,
    extra_env: dict[str, str] | None = None,
) -> bool:
    result = run_vm(relative_path, extra_env)
    output = result.stdout + result.stderr
    if result.returncode != 0 and expected in output:
        print(f"PASS  {relative_path} -> exit {result.returncode}, contains {expected!r}")
        return True

    print(f"FAIL  {relative_path}")
    print(f"  expected nonzero exit and {expected!r}")
    print(f"  actual exit: {result.returncode}")
    print(f"  output: {output.strip()!r}")
    return False

# Run external_ir tests.
def check_external_ir(relative_path: str, expected: str, ir_relative: str) -> bool:
    ir_path = LIB_DIR / ir_relative
    if ir_path.exists():
        ir_path.unlink()

    result = run_vm(relative_path)
    actual = result.stdout.rstrip("\n")
    if result.returncode == 0 and actual == expected and ir_path.exists():
        print(f"PASS  {relative_path} -> {actual} (created {ir_relative})")
        return True

    print(f"FAIL  {relative_path}", file=sys.stderr)
    print(f"  expected: {expected!r} and {ir_relative!r} created")
    print(f"  actual:   {actual!r} (exit {result.returncode}), ir exists: {ir_path.exists()}")
    if result.stderr:
        print(f"  stderr:   {result.stderr.strip()!r}")
    return False

def check_custom_lib_path() -> bool:
    """Verify that VM_LIB_PATH is honored for user functions and IR output."""
    source = VM_CWD / "lib" / "test_ir_compile.vmasm"
    if not source.is_file():
        print("FAIL  custom VM_LIB_PATH: missing lib/test_ir_compile.vmasm")
        return False

    with tempfile.TemporaryDirectory(prefix="vm-lib-") as temp:
        custom_lib = Path(temp)
        shutil.copy2(source, custom_lib / source.name)
        result = run_vm(
            "tests/08_external_function_compiles_ir.vmasm",
            {"VM_LIB_PATH": str(custom_lib)},
        )
        actual = result.stdout.rstrip("\n")
        ir_path = custom_lib / "test_ir_compile.ir"
        if result.returncode == 0 and actual == "A" and ir_path.exists():
            print(f"PASS  custom VM_LIB_PATH -> {actual} (created {ir_path.name})")
            return True

        print("FAIL  custom VM_LIB_PATH")
        print(f"  expected: 'A' and test_ir_compile.ir created")
        print(f"  actual:   {actual!r} (exit {result.returncode}), ir exists: {ir_path.exists()}")
        if result.stderr:
            print(f"  stderr:   {result.stderr.strip()!r}")
        return False

# Run native tests.
def run_native_tests() -> tuple[int, int]:
    library = build_native_library()
    if library is None:
        print("FAIL  native C test library")
        return 0, len(NATIVE_TESTS) + 2

    print(f"  library: {library.relative_to(WORKSPACE)}")

    passed = 0
    failed = 0
    env = {"VM_LIBRARIES": str(library)}

    for path, expected in NATIVE_TESTS:
        if check_output(path, expected, env):
            passed += 1
        else:
            failed += 1

    native_dir = LIB_DIR / "native"
    native_dir.mkdir(parents=True, exist_ok=True)
    installed = native_dir / library.name
    try:
        shutil.copy2(library, installed)
        if check_output(
            "vm_native_lib_test/tests/native_hello.vmasm",
            "42",
            {"VM_LIBRARIES": ""},
        ):
            passed += 1
        else:
            failed += 1
    finally:
        installed.unlink(missing_ok=True)
        try:
            native_dir.rmdir()
        except OSError:
            pass

    if check_error(
        NATIVE_MISSING_TEST,
        'UnknownFunctionCalling("native_hello")',
        {"VM_LIBRARIES": str(WORKSPACE / "does-not-exist")},
    ):
        passed += 1
    else:
        failed += 1

    return passed, failed


def cleanup_function_ir() -> None:
    """Remove cached IR for functions provided by this test suite."""
    for name in ("newstring.ir", "test_ir_compile.ir"):
        (LIB_DIR / name).unlink(missing_ok=True)


def cleanup_ir() -> None:
    for pattern in ("*.ir", "errors/*.ir"):
        for path in TESTS_DIR.glob(pattern):
            path.unlink(missing_ok=True)
    cleanup_function_ir()


def main() -> int:
    if not build(): # check: is it the latest version? can it pass the build?
        return 1

    cleanup_function_ir()

    passed = 0
    failed = 0

    print("== normal ==")
    for path, expected in NORMAL_TESTS:
        if check_output(path, expected):
            passed += 1
        else:
            failed += 1

    print("\n== math ==")
    for path, expected in MATH_TESTS:
        if check_output(path, expected):
            passed += 1
        else:
            failed += 1

    print("\n== errors ==")
    for path, expected in ERROR_TESTS:
        if check_error(path, expected):
            passed += 1
        else:
            failed += 1

    print("\n== external function IR ==")
    for path, expected, ir in EXTERNAL_IR_TESTS:
        if check_external_ir(path, expected, ir):
            passed += 1
        else:
            failed += 1

    print("== custom VM_LIB_PATH ==")
    if check_custom_lib_path():
        passed += 1
    else:
        failed += 1

    print("== native C loader ==")
    native_passed, native_failed = run_native_tests()
    passed += native_passed
    failed += native_failed

    print("== free tests ==")
    for path, expected, is_error_test in FREE_TESTS:
        if is_error_test:
            if check_error(path, expected):
                passed += 1
            else:
                failed += 1
        else:
            if check_output(path, expected):
                passed += 1
            else:
                failed += 1

    print("== label tests ==")
    for path, expected in LABEL_TESTS:
        if check_output(path, expected):
            passed += 1
        else:
            failed += 1

    cleanup_ir()
    print(f"\npassed: {passed}, failed: {failed}")
    return 0 if failed == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
