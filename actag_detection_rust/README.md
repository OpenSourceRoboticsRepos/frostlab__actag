# Actag Detection - Rust

*NOTE: This open source library is currently a work in progress. The code is written for Python 3.9 and up, and is ready to be used. However, documentation, licensing, examples, and tests are currently a work in progress.*

This module contains optimized Rust versions of the functions found in the [actag_detection](https://bitbucket.org/frostlab/actag/src/master/actag_detection/) module. By default, these functions are used in favor of the Python versions to enable fast AcTag detection. 

## Using this module

To use this module, you will need a [conda](https://docs.conda.io/en/latest/) virtual environment setup with Python 3.9+. Install any necessary dependencies into your virtual environment with the following command:

```
pip install -r requirements.txt
```

Next, run the following command to install this Rust module as the "actag_optimized_functions" library in your Python environment:

```
maturin develop --release
```

## Running Test Cases

Due to a [known issue](https://stackoverflow.com/questions/71744403/pyo3-linker-error-when-using-extension-module-feature) with the pyo3 Rust library, running the command ```cargo test``` will cause linking errors when the extension-module feature is active. To get around this, run the following command instead:

```
cargo test --no-default-features
```

Also, make sure that you aren't in a virtual environment, as this will interfere with the Rust testing process.