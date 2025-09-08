# Amaranth

`Amaranth` is a toy stack-based assembly-like language.

## [Documentation](https://stratagyn.github.io/amaranth)

## Example: Fibonacci Sequence

```
.fib:
    dup
    dup
    1
    eq
    swap
    0
    eq
    or
    jz[.fibr]
    end
    
.fibr:
    dup
    1
    sub
    begin[.fib]
    swap
    2
    sub
    begin[.fib]
    add
    end
```

## Using Immediate Syntax + Conditional

```
.fib:
    dupn[2]
    eq[1]
    swap
    eq[0]
    or
    {
        dup
        sub[1]
        begin[.fib]
        swap
        sub[2]
        begin[.fib]
        add
        end
    }
    ifn
    end
```