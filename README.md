# advent-of-code-2026

To format:
```bash
cd runner
cargo fmt
cd ../days
cargo fmt
cd ../helpers
cargo fmt
cd ..
```

To run:
```bash
cd runner
cargo run --release
cd ..
```

The runner downloads inputs and submits answers automatically. It needs your
Advent of Code session cookie in the `AOC_SESSION` environment variable:
```bash
export AOC_SESSION=<value of the "session" cookie on adventofcode.com>
```
