# Virtual tables in rust

Rust and c++ do virtual tables look different.
While c++ does not have a consistent ABI we can use a common feature of the existing ABIs

All of this in service of not having to use c++

we are simulating the virtual interfaces by adding a pointer to a virtual table:

```
struct ... {
    vtable: *mut (*const fn(...) -> ..., ...)
    bar: i32,
    ...
}
```
Where the functions in vtable are functions in the struct.
