# Variables

Before using variables, you should know where the variables exist.

1. Stack: stack is a global container used for temp variables or args passing.
2. Heap: heap is a global container for variables which need to survive longer.

<br/>How to **take a peek** to the memory?
<br/>use `vm_runtime debug <your_file>`, instead of  `vm_runtime run <your_file>`.

## 1. Stack variables

Stack variables depend on the specific convention, especially when you call  a function.

<br/>See the example:

```vmasm
# a variable, whose value equals 10 (int)
push 10

# a variable, whose value is a float 1.23
push 1.23

# a variable, whose value is a character 'A'.
# prefix `c` stands for `character`
push cA

# a variable, whose value is a pointer 8
# prefix `p` stands for `pointer`
push p8

# After that, the stack memory becomes: [Integer(10), Float(1.23), Character(65), Pointer(8)]

# pop the `Pointer(8)`
pop
```

Note: the `pop` is the alias of the `remove`, in fact, `remove` only delete the value in the top of the stack.

<br/>If you wanna know more about the types of variables, see [types](#Types) for further infomation.

## 2. Heap variables

Heap variable are stored in the heap, to read/write it, you need use `pointer` .

<br/>See the example:

```vmasm
# create a string, using args.
# format: new <Type_Name> <Args>(optional)
# you will get a pointer(in stack) and the object itself(in heap).
new string Hello, World

# take a peek to the memory:
# stack: [Pointer(0)]
# heap: [Object(String { content: "Hello, World" } )]

# there is a pointer, pointing at the object.

# let's print it.
call print

# function `print` will consume a value in the top of the stack, and print it.

# stack: []
# heap: [Object(String { content: "Hello, World" } )]

# the value is still alive.
# if you don't need it, 
# please use `free` or `freei` to release it.
# otherwise, it will occupied the memory, till OOM.
push p0
freei

```

It will print `Hello, World` (without newline `\n`) to the console.

<br/>However, it's hard to make sure that the pointer is legal. As a result, you should consider code below:

```vmasm
# if unnessary, please do not push a pointer.
# Because it's hard to make sure that the pointer is validated.
# try this:
new string Hello, World

# get the copy of the pointer, also the `dup`
copy
call print
freei
```

We think it's ***safe*** , even the `string` hasn't been allocated in `0`.

## Types

There are two kind of the types: [`StackValue`](#StackValue) and [`Object`](#Object).

### StackValue

StackValue is the type can be stored in the stack and heap.

1. Integer: it's a `i32` type
2. Float: it's a `f64` type
3. Character: it's a `u8` type, but if you `call print` or do other operation, it will be convert as char.
4. Pointer: it's a `usize` type, refer the index of the heap.
   <br/>

### Object

Object is the type which can only stored in the heap.

Often, the reason is that `Object` may occupy too much memory space.  (the author is lazy?)<br/>

To create instance, please use `new <Type_Name> <Args>(Optional)`. It will push the pointer of the object.

```vmasm
new string Hello
new string World
call std/string/concat
call print
# echo WorldHello(without newline '\n')
```

The memory of the Object should be released mannually.
