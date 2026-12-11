"""Headless sonar AcTag detection demo (replication helper).

Runs the AcTag detector (Rust backend, as in example_scripts/) on the bundled
example sonar image and on the first N frames of the bundled sonar video,
prints per-frame detections, compares runtime with the pure-Python backend on
the still image, and writes annotated images to OUT_DIR.
"""
import importlib.util
import os
import sys
import time
from collections import Counter

import cv2
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt

from actag import AcTag

REPO = os.environ.get("ACTAG_REPO", "/actag")
OUT = os.environ.get("OUT_DIR", "/out")
N_FRAMES = int(os.environ.get("N_FRAMES", "0"))  # 0 = whole video (574 frames)
os.makedirs(OUT, exist_ok=True)


def load_example(name):
    path = os.path.join(REPO, "example_scripts", name + ".py")
    spec = importlib.util.spec_from_file_location(name, path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


polar = load_example("detect_actag_polar_plotting")
video = load_example("detect_actag_video")

PARAMS = dict(min_range=0.1, max_range=1.5, horizontal_aperture=1.0472,
              tag_family="AcTag24h10", tag_size=0.130628571428644)

# --- 1. still image (parameters of detect_actag_polar_plotting.py) ---
img = cv2.imread(os.path.join(REPO, "example_scripts", "exampleSonarImage.png"), cv2.IMREAD_GRAYSCALE)
rust = AcTag(**PARAMS, quads_random_seed=9)
t0 = time.time(); tags = rust.run_detection(img); t_rust = time.time() - t0
# the Python backend draws different RANSAC samples for the same seed; use the
# deterministic sampling mode (as tests/test_cases.py does) for a like-for-like timing
py = AcTag(**PARAMS, quads_use_same_random_vals=True, use_optimized_rust_code=False)
rs2 = AcTag(**PARAMS, quads_use_same_random_vals=True)
tags_rs2 = rs2.run_detection(img)
t0 = time.time(); tags_py = py.run_detection(img); t_py = time.time() - t0
print(f"[sonar] image {img.shape[1]}x{img.shape[0]}: {len(tags)} tag(s) (rust {t_rust*1000:.1f} ms), "
      f"same-random-vals mode: rust {len(tags_rs2)} tag(s), python {len(tags_py)} tag(s) ({t_py:.2f} s), "
      f"ids rust={[int(t[0]) for t in tags_rs2]} python={[int(t[0]) for t in tags_py]}")
for t in tags:
    print(f"[sonar]   id={t[0]} corners(row,col)={t[1].tolist()} range/azimuth={[[round(float(v),3) for v in p] for p in t[2]]}")
cv2.imwrite(os.path.join(OUT, "sonar_image_detections.png"), video.visualize_decoded_tags(img, tags))
polar.plot_tags_polar(img, 60, 0.1, 1.5, tags, title="Detected Tags")
plt.savefig(os.path.join(OUT, "sonar_image_polar.png"), dpi=120)
image_ok = len(tags) >= 1 and all(int(t[0]) == 0 for t in tags)

# --- 2. video frames (parameters of detect_actag_video.py) ---
det = AcTag(**PARAMS, quads_use_same_random_vals=True)
cap = cv2.VideoCapture(os.path.join(REPO, "example_scripts", "exampleSonarVideo.mp4"))
total = int(cap.get(cv2.CAP_PROP_FRAME_COUNT))
ids = Counter(); frames_with = 0; frames_with_id0 = 0; times = []
writer = None
for i in range(total if N_FRAMES <= 0 else min(N_FRAMES, total)):
    ok, frame = cap.read()
    if not ok:
        break
    g = cv2.cvtColor(frame, cv2.COLOR_BGR2GRAY)
    t0 = time.time(); d = det.run_detection(g); times.append(time.time() - t0)
    frames_with += bool(d)
    frames_with_id0 += any(int(t[0]) == 0 for t in d)
    ids.update(int(t[0]) for t in d)
    print(f"[sonar] frame {i:3d}: {len(d)} tag(s) ids={[int(t[0]) for t in d]}")
    vis = video.visualize_decoded_tags(g, d)
    if writer is None:
        writer = cv2.VideoWriter(os.path.join(OUT, "sonar_video_detections.avi"),
                                 cv2.VideoWriter_fourcc(*"MJPG"), 10, (vis.shape[1], vis.shape[0]))
    writer.write(vis)
if writer:
    writer.release()
n = len(times)
print(f"[sonar] video: {frames_with}/{n} frames with >=1 tag, ids seen {dict(ids)}, "
      f"mean {1000*sum(times)/max(n,1):.1f} ms/frame (rust)")
# The bundled video shows a single AcTag (id 0) in every frame. Any other id is a
# false positive (24h10 decoding allows up to 4 bit corrections on noisy sonar data).
# The paper gives no per-frame rate for this clip: require id-0 detections in >= 25% of
# frames and >= 80% of all detections to be id 0.
n_det = sum(ids.values())
frames_id0 = frames_with_id0
prec = ids[0] / max(n_det, 1)
print(f"[sonar] video: id 0 detected in {frames_id0}/{n} frames ({100*frames_id0/max(n,1):.1f}%), "
      f"{n_det - ids[0]} false-id detections of {n_det} ({100*(1-prec):.1f}%)")
video_ok = n > 0 and frames_id0 / n >= 0.25 and prec >= 0.8
ok = image_ok and video_ok
print(f"[sonar] RESULT: {'PASS' if ok else 'FAIL'}")
sys.exit(0 if ok else 1)
