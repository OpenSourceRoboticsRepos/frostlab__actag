# AcTag (Norman, Butterfield, Mangelson, IROS 2023) - replication image.
#
# Builds the Rust/PyO3 detector wheel with maturin (as upstream CI does), the
# Java AcTag family generator (ant), and AprilRobotics/apriltag v3.3.0 with the
# AcTag24h10 family patched into its Python wrapper (docs/guides/actag_detection.md).
# CPU only, no network access needed at run time, data bundled (example_scripts/).
#
#   docker build --progress=plain -t osrr/frostlab__actag:demo .
#   docker run --rm --name osrr_actag -e NVIDIA_VISIBLE_DEVICES=void \
#       -v /tmp/actag_out:/out osrr/frostlab__actag:demo
#
# Default command: docker/run_demo.sh  ->  upstream unit tests (Python vs Rust,
# extensive mode), sonar detection on the example image + the 574-frame video,
# camera detection via apriltag, AcTag family generation; ends with
# "[demo] RESULT: PASS|FAIL". Annotated images are written to /out.
FROM python:3.10-bookworm

ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update && apt-get install -y --no-install-recommends \
        build-essential m4 cmake libgl1 libglib2.0-0 ant default-jdk-headless \
    && rm -rf /var/lib/apt/lists/*

# Rust toolchain of the paper's era (Cargo.lock from 2023; pyo3 0.16, rug 1.18)
ENV RUSTUP_HOME=/opt/rustup CARGO_HOME=/opt/cargo PATH=/opt/cargo/bin:$PATH
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | \
        sh -s -- -y --profile minimal --default-toolchain 1.72.0

RUN pip install --no-cache-dir numpy==1.26.4 opencv-python-headless==4.8.1.78 \
        matplotlib==3.8.4 maturin==1.4.0 patchelf

# apriltag 3.3.0 with the AcTag24h10 family added to the Python wrapper
COPY actag_families/actag_files_for_apriltag/AcTag24h10 /tmp/actag24h10
RUN git clone --depth 1 -b v3.3.0 https://github.com/AprilRobotics/apriltag.git /opt/apriltag \
    && cd /opt/apriltag \
    && cp /tmp/actag24h10/tagAcTag24h10.c /tmp/actag24h10/tagAcTag24h10.h . \
    && sed -i 's/#include "tag36h11.h"/#include "tag36h11.h"\n#include "tagAcTag24h10.h"/' apriltag_pywrap.c \
    && sed -i 's/^\( *\)_(tag36h11)\( *\)\\$/\1_(tag36h11)\2\\\n\1_(AcTag24h10)\2\\/' apriltag_pywrap.c \
    && grep -n "AcTag24h10" apriltag_pywrap.c \
    && cmake -B build -DCMAKE_BUILD_TYPE=Release -DBUILD_EXAMPLES=OFF \
    && cmake --build build -j8 && cmake --install build && ldconfig

COPY . /actag
WORKDIR /actag
# Same steps as upstream .drone.yml (without `cargo update`, to keep the 2023 lockfile);
# --no-deps: the wheel would otherwise pull opencv-python 5 + numpy 2 (breaks the apriltag module)
RUN maturin build --release -i python3.10 && pip install --no-cache-dir --no-deps target/wheels/*cp310*.whl \
    && python -c "import actag, actag.rust_impl, apriltag; print(\"imports ok\")"

ENV MPLBACKEND=Agg
CMD ["bash", "/actag/docker/run_demo.sh"]
