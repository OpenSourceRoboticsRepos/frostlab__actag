"""Headless camera AcTag detection (apriltag v3.3.0 + AcTag24h10), adapted from
example_scripts/detect_actag_with_apriltag.py without the cv2.imshow window."""
import os
import sys

import cv2
import numpy as np
from apriltag import apriltag

REPO = os.environ.get("ACTAG_REPO", "/actag")
OUT = os.environ.get("OUT_DIR", "/out")
os.makedirs(OUT, exist_ok=True)

image = cv2.imread(os.path.join(REPO, "example_scripts", "exampleCameraImage.png"), cv2.IMREAD_COLOR)
grey = cv2.cvtColor(image, cv2.COLOR_BGR2GRAY)
inv = np.invert(grey)  # AcTags are inverted AprilTags
dets = apriltag("AcTag24h10").detect(inv)
print(f"[camera] image {image.shape[1]}x{image.shape[0]}: {len(dets)} tag(s)")
for d in dets:
    print(f"[camera]   id={d['id']} hamming={d['hamming']} margin={d['margin']:.1f} "
          f"center={np.round(d['center'], 1).tolist()}")
    pts = np.int32(d['lb-rb-rt-lt']).reshape(-1, 1, 2)
    cv2.polylines(image, [pts], True, (0, 255, 0), 6)
    cv2.putText(image, f"#{d['id']}", tuple(np.int32(d['center'])), cv2.FONT_HERSHEY_SIMPLEX, 3, (0, 255, 0), 5)
cv2.imwrite(os.path.join(OUT, "camera_detections.png"), image)
ok = len(dets) >= 1
print(f"[camera] RESULT: {'PASS' if ok else 'FAIL'}")
sys.exit(0 if ok else 1)
