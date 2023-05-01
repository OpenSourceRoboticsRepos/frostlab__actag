# Actag Detection - Rust

*NOTE: This open source library is currently a work in progress. The code is written for Python 3.10 and up, and is ready to be used. However, documentation, licensing, examples, and tests are currently a work in progress.*

## Using this module

Run the following command to install this Rust module as the actag library in your Python environment:

```
maturin develop --release
```

## Running Test Cases

Due to a [known issue](https://stackoverflow.com/questions/71744403/pyo3-linker-error-when-using-extension-module-feature) with the pyo3 Rust library, running the command ```cargo test``` will cause linking errors when the extension-module feature is active. To get around this, run the following command instead:

```
cargo test --no-default-features
```

Also, make sure that you aren't in a virtual environment, as this can also mess up the testing process.