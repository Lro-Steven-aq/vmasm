# Memory Model

## Stack Memory
This the main place to save the temp value(s).

```graph
[
    Top,
    Next,
    Next,
    ...,
    Bottom
]
```
<br/>
Each operation if it needs args should pass it (or "them") through `stack`.<br/>
For example:

```vmasm
push 99
# Stack: [Integer(99)]

call print
# Stack: []
# `print` function consumes one argument in the top of the stack.
```

<br/>
<br/>
The operations also "return" the value to the top of the `stack`.<br/>
For example:

```vmasm
# in "lib/" directory, file name: func.vmasm

# stack: [..., ]
push cH

# stack: [..., Character(H)]
call print

# stack: [..., ]

# the stack is the same in the beginning. 
# As a result, we regard this: It does not require arguments.
```

The main file:
```vmasm
# file name: main.vmasm
# call the `func`

# stack now: []

call func
# stack now: []
```
How to run?
```shell
 $ VM_LIB_PATH=lib vm_runtime run main.vmasm
```


## Heap Memory
This the the most important part of the memory.<br/>
Heap is some place we place big-sized object, for example `String`.
We use [`Vec<HeapValue>` and `free_list`](architecture.md#heap-memory), to organize it.
The default value is `<HeapValue as Default>::default()`, which is `HeapValue::Uninitialized`.<br/>
We allow you use `random pointer` to `heap_memory.set(pointer, value)` if you can make sure that the pointer is validated.

```vmasm
new string Hello, World
pop
# remove the pointer

push p0
# we are sure about the pointer is legal.

call print
# it works.

free 0
# free with the pointer=0
```

