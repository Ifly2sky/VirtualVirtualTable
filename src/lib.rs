use std::ffi::c_void;

pub trait Add {
    extern "C" fn add(&self) -> i32;
    extern "C" fn sub(&self) -> i32;
}

// vtable ptr has to be first value
#[allow(clippy::type_complexity)]
#[repr(C)]
pub struct Adder {
    //vtable: *mut VTable,
    vtable: *mut (*const fn(&Adder) -> i32, *const fn(&Adder) -> i32),
    a: i32,
    b: i32,
}

impl Add for Adder {
    #[unsafe(no_mangle)]
    extern "C" fn add(&self) -> i32 {
        self.a + self.b
    }
    #[unsafe(no_mangle)]
    extern "C" fn sub(&self) -> i32 {
        self.a - self.b
    }
}

#[allow(unused)]
#[repr(C)]
struct VTable {
    add: *const fn(&Adder) -> i32,
}

// my future case needs this
#[allow(unused)]
static mut TABLE: VTable = VTable {
    add: Adder::add as *const _,
};

#[allow(clippy::type_complexity)]
static mut TEST_TEMP: (*const fn(&Adder) -> i32, *const fn(&Adder) -> i32) =
    (Adder::add as *const _, Adder::sub as *const _);
static mut VALUE: Adder = Adder {
    //vtable: &raw mut TABLE,
    vtable: &raw mut TEST_TEMP,
    a: 2,
    b: 3,
};

#[unsafe(no_mangle)]
pub extern "C" fn fetch_virtual() -> *mut c_void {
    &raw mut VALUE as *mut c_void
}
