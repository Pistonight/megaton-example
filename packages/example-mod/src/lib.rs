
// look at this file and include/example-mod/my_mod.h at the same time

// here, we are using the cxx crate to do Rust-C++ interop
// see https://cxx.rs/index.html
#[cxx::bridge]
mod ffi {

    // anything declared inside #[cxx::bridge]
    // essentially becomes "visible" to foreign code
    

    #[namespace = "example"] 
    // ^ this means everything inside is in namespace example { ... }
    unsafe extern "C++" {
        // this includes include/example-mod/my_mod.h
        // the include path is defined in the build script
        include!("example-mod/my_mod.h");

        // declaring it here makes the function "visible" to Rust
        // as you can see, this function is also declared in my_mod.h
        fn init_function_in_c();
    }

    #[namespace = "example_rs"]
    // ^ this means everything inside will be generated as namespace example_rs { ... }
    extern "Rust" {
        // declaring the function here makes the function "visible" to C++
        fn get_int_from_rust(input: i32) -> i32;
    }
}

// this is just a normal Rust function, correspond
// to the "declaration" we put above
fn get_int_from_rust(input: i32) -> i32 {
    input + 42
}

// this shows raw FFI without using the cxx crate
// `no_mangle` makes the symbol exported from the final
// staticlib as-is.

// we want to eventualy hide all the no_mangle and unsafe stuff
// from the user, since those are implementation details.
// we can do this through a proc-macro, something like:
// ```rust
// #[megaton::main]
// fn main() {
//     ffi::init_function_in_c
// }
// ```
//
// The #[megaton::main] attribute is a macro that
// generates (some code equivalent to) the code below:

#[unsafe(no_mangle)]
extern "C" fn __megaton_rust_main() {
    // here just as an example, we call back to C code
    // to actually do the init,
    // but imagine the user might want to do some rust-side
    // initialization
    ffi::init_function_in_c();
}

// Now, keep this file open, close example-mod/my_mod.h, and open src/main.cpp
