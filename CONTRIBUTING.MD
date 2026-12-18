# Welcome to doing contributing(s) to VMASM !

> Beauty is better than ugly,
> Simple is better than complex,
> Complex is better than complicated,
> Flat is better that nested,
> Readability counts.
> ------------ quoted from `python -m this`

> You should not be rude.
## Types of contributings
We are happy with the type: `issues`, `docs`, `code(pr)`, `tests`.<br/>
Before you raise your `issue`, please search all `issues` for your topic and see: is there existed, abandoned or merged issue?<br/>
If existed, you shouldn't raise a new `issue` again.<br/>


## Toolchain and environment.
Rust 1.98.1 is required.<br/>
```shell
 $ rustup toolchain install 1.98.1
```
Your work must follow `rust-toolchain.toml`.<br/>
It's locked, we will not upadte it unless maintaner(s) and author discussed that it's nessary to follow the latest rust version.<br/>

## Before submitting
Run all the tests and format your code.<br/>
```shell
 $ cargo fmt
 $ cargo test --workspace
 $ cargo clippy --workspace
 $ # cargo doc --workspace --no-deps (if you wanna read rustdoc)
```
Note: Coding style should follow `rustfmt`

## Submit docs
1. If your docs are `rustdoc`.<br/>
You should ensure the code inside should not expire(should not use `no_run` or `ignore`).<br/>
2. If your docs are `md files`.<br/>
Move it to `docs/`, just like [docs/example_doc.md](docs/example_doc.md).<br/>
Do not write too much code, because the author/maintaner(s) will check it weekly (maybe).

## Submit a Pull Request.
1. Submit a `Pull Request`, refer to your `issue` in the first line of your main body.<br/>
You should descibe "why do so" and "what has changed" clearly.<br/>
Each new public api should be stable and has its own doc-comment, if nessary, update `docs/`.<br/>
2. Wait for author/maintaner(s)'s review. <br/>
\[Note\]: if your PR failed in ci, unit test or tests in `tests/`, we are sure it will not be passed.<br/>
\[Note\]: in this time, author/maintaner(s) may merge it into a new branch: `pr/{pr:author}-{pr:id}`, BUT it doesn't mean that your pr has passed.<br/>
4. If we decide to merge your PR, we will try to send you a email to express congratulations.

## Submit tests
1. Unit tests. write them near the definition: in the `private mod tests`.
2. Other tests. put them to `tests/`, and add this target to `scripts/run_tests.py`.

<br/>
<br>

Author's Email: lr.s.aq@foxmail.com