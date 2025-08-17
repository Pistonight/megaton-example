#pragma once

// look at this file and "src/lib.rs" at the same time

// the user will probably have some "outmost" namespace
// that they put all of their code in.
// Here we assume it's "example"
namespace example {

// here, we define some functions that are exposed to Rust
// we also need to dupe the declaration on the Rust side

void init_function_in_c();

}
