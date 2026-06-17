use std::ffi::c_void;

pub trait Add {
    extern "C" fn add(&self) -> i32;
}

// vtable ptr has to be first value
#[repr(C)]
pub struct Adder {
    vtable: *mut VTable,
    a: i32,
    b: i32,
}

impl Add for Adder {
    #[unsafe(no_mangle)]
    extern "C" fn add(&self) -> i32 {
        self.a + self.b
    }
}

#[repr(C)]
struct VTable {
    add: *const fn(&Adder) -> i32,
}

// my future case needs this
static mut TABLE: VTable = VTable {
    add: Adder::add as *const _,
};
static mut VALUE: Adder = Adder {
    vtable: &raw mut TABLE,
    a: 2,
    b: 3,
};

#[unsafe(no_mangle)]
pub extern "C" fn fetch_virtual() -> *mut c_void {
    &raw mut VALUE as *mut c_void
}
