
# Setup

You need to have the `megaton` Rust toolchain, installed with the new megaton build tool

```
megaton toolchain install -k
```

`-k` will keep the toolchain source (around 20GB, you can omit it if you don't have enough disk space),
keeping the toolchain source will make it faster if you need to debug the toolchain or change
stuff in the toolchain and rebuild.

If you are in the megaton repo, run `cargo run -- toolchain install -k` instead.

Before the Build Tool Team develop the new CLI, you also need the old `megaton` CLI.

Clone a version of the megaton repo to `megaton-old` somewhere, then follow https://megaton.pistonite.dev
to set it up.

Now you should have megaton ready to run.

You also need `task` and `magoo` from `mono-dev`.

Once all of the tools are installed, clone this repo, and run

```
magoo install
```

You should be good to go after that
