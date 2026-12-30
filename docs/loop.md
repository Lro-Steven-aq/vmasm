# Loops

In fact, there is no keywords for loops.

As a result, we suggest use `variable-check-jump_back`<br/>
For example:

```vmasm
# this is a such-like `for-loop`; also, it can be regard as `while-loop`.
# set times
push 10
# loop body start
loop:
    new string Hello
    copy 
    call print

    # release it in time, otherwise there may OOM
    freei
    push 1

    # considering the arguments' order.
    swap
    sub
 
    # compare with zero: equals=0, greater_than=1, less_than=-1
    push 0
    cmp

    # if true (if not zero), then jump back
    jnz loop

    # exit in time
    exit
```
So, first set your condition guard, 
next, mark the main body with a label (in fact, also you can use `pc` number,  but we do not suggest so),
then, do the judgement in the main body, and ... Jump  back or Jump outside in time!

