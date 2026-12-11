# CLAUDE.md

## What this is

AcTag (Norman, Butterfield, Mangelson, "AcTag: Opti-Acoustic Fiducial Markers for Underwater Localization and
Mapping", IROS 2023): fiducial markers visible both to an imaging sonar and a camera. In sonar images the
detector returns, per tag, the ID and the four corner landmarks in pixel and range/azimuth coordinates; in camera
images AcTags are detected as (inverted) AprilTags with the stock AprilRobotics `apriltag` library after adding
the AcTag family to it. Python package `actag` v1.0.1 (PyPI) with a Rust (PyO3) re-implementation `actag.rust_impl`
that is used by default; Java family generator derived from apriltag-generation.

## Layout

- `python/actag/` - pure-Python pipeline: `actag_src.py` (`AcTag` class, `run_detection`), `median_filter.py`,
  `adaptive_threshold.py`, `contour_identification.py`, `quad_fitting.py` (RANSAC line fits -> quads),
  `tag_decoding.py`, `sonar_parameters.py`, `tag_parameters.py`; `generated_families/AcTag24h{4,6,8,10}.java`
  (family codes, parsed at run time).
- `src/` - Rust mirror of the same stages (`filters.rs`, `contours.rs`, `quad_fitting.rs`, `tag_detection.rs`,
  `lib.rs` PyO3 module); `Cargo.toml`/`Cargo.lock` (pyo3 0.16.5, rug =1.18 -> builds GMP from source, needs m4);
  `benches/` criterion bench. `pyproject.toml` builds the wheel with maturin (`module-name = actag.rust_impl`).
- `tests/test_cases.py` - unittest: each Python stage vs its Rust twin on `example_scripts/exampleSonarImage.png`
  and `tests/test_data/`; full-pipeline equality on 5 video frames (30 with `RUN_EXTENSIVE_TESTS=True`).
- `example_scripts/` - `detect_actag_polar_plotting.py`, `detect_actag_video.py` (sonar, GUI windows),
  `detect_actag_with_apriltag.py` (camera); bundled `exampleSonarImage.png`, `exampleSonarVideo.mp4` (574 frames),
  `exampleCameraImage.png`.
- `actag_families/` - Java generator (`src/april/tag/*.java`, `build.xml`, `generateAcTags.sh -d <bits> -h <hamming> [-i]`),
  generated images (`image_files/`) and C files for apriltag (`actag_files_for_apriltag/`).
- `docs/` - Sphinx docs (readthedocs). `.drone.yml` - upstream CI (python:3.10/3.11 + rustup + maturin + tests).

## Build / run (upstream)

```bash
pip install -r requirements.txt
maturin build --release && pip install target/wheels/*.whl   # `maturin develop` is unsupported (family files)
python tests/test_cases.py
cd example_scripts && python detect_actag_polar_plotting.py
```

`AcTag(..., use_optimized_rust_code=False)` switches to the Python implementation.

## Docker (replication)

- `Dockerfile` (`python:3.10-bookworm`): rustup toolchain 1.72.0, numpy 1.26.4 / opencv-python-headless 4.8.1.78 /
  matplotlib 3.8.4 / maturin 1.4.0; builds AprilRobotics/apriltag v3.3.0 with `tagAcTag24h10.{c,h}` added and
  `_(AcTag24h10)` appended to `SUPPORTED_TAG_FAMILIES` in `apriltag_pywrap.c` (the steps of
  `docs/guides/actag_detection.md`); `maturin build --release` + pip install of the wheel (no `cargo update`, so the
  2023 `Cargo.lock` is used). CPU only.
- `docker/run_demo.sh` (default CMD): (1) `tests/test_cases.py` with `RUN_EXTENSIVE_TESTS=True`, (2)
  `docker/demo_sonar.py`, (3) `docker/demo_camera.py`, (4) `generateAcTags.sh -d 16 -h 7 -i` on a copy of the repo
  in /tmp (as in CI); prints `[demo] RESULT: PASS|FAIL`. Outputs in `$OUT_DIR` (/out).
- `docker/demo_sonar.py` - headless version of the sonar examples (reuses their plotting helpers): still image with
  Rust backend + Rust vs Python in deterministic sampling mode (timing), all 574 video frames (`N_FRAMES` to limit), pass if id 0 (the only tag in the clip) is found in >=25% of frames and >=80% of detections are id 0, annotated PNG/polar plot/AVI.
- `docker/demo_camera.py` - headless version of `detect_actag_with_apriltag.py`.
