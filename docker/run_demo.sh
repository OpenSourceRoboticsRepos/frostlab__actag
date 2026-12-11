#!/bin/bash
# AcTag replication demo: unit tests, sonar detection, camera detection, family generation.
set -u
cd /actag
export OUT_DIR=${OUT_DIR:-/out}
mkdir -p "$OUT_DIR"
declare -A R

echo "===== [1/4] upstream tests/test_cases.py (Python vs Rust, RUN_EXTENSIVE_TESTS=${RUN_EXTENSIVE_TESTS:-True}) ====="
RUN_EXTENSIVE_TESTS=${RUN_EXTENSIVE_TESTS:-True} python tests/test_cases.py && R[tests]=PASS || R[tests]=FAIL

echo "===== [2/4] sonar detection (example image + video frames) ====="
python docker/demo_sonar.py && R[sonar]=PASS || R[sonar]=FAIL

echo "===== [3/4] camera detection with apriltag + AcTag24h10 ====="
python docker/demo_camera.py && R[camera]=PASS || R[camera]=FAIL

echo "===== [4/4] AcTag family generation (AcTag16h7, as in upstream CI) ====="
rm -rf /tmp/gen && cp -r /actag /tmp/gen && cd /tmp/gen/actag_families
if timeout 600 ./generateAcTags.sh -d 16 -h 7 -i > /tmp/gen.log 2>&1 \
   && [ -f ../python/actag/generated_families/AcTag16h7.java ] \
   && [ -f image_files/AcTag16h7/mosaic.png ] \
   && [ -f actag_files_for_apriltag/AcTag16h7/tagAcTag16h7.c ]; then
    R[generation]=PASS
    grep -iE "tag family|codes|Finished" /tmp/gen.log | tail -5
    echo "[gen] $(head -1 ../python/actag/generated_families/AcTag16h7.java | sed 's|/\*\* ||'); $(ls image_files/AcTag16h7/tag16_07_*.png | wc -l) tag images, C files for apriltag written"
    cp image_files/AcTag16h7/mosaic.png "$OUT_DIR/AcTag16h7_mosaic.png"
else
    R[generation]=FAIL; tail -30 /tmp/gen.log
fi
cd /actag

echo "===== summary ====="
status=PASS
for k in tests sonar camera generation; do echo "[demo] $k: ${R[$k]}"; [ "${R[$k]}" = PASS ] || status=FAIL; done
echo "[demo] RESULT: $status"
[ "$status" = PASS ]
