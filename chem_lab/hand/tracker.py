import math
import os
import time
import urllib.request
import socket

import cv2
import mediapipe as mp
from mediapipe.tasks import python as mp_python
from mediapipe.tasks.python import vision

HERE = os.path.dirname(os.path.abspath(__file__))
MODEL_PATH = os.path.join(HERE, "hand_landmarker.task")
MODEL_URL = (
    "https://storage.googleapis.com/mediapipe-models/"
    "hand_landmarker/hand_landmarker/float16/1/hand_landmarker.task"
)

if not os.path.exists(MODEL_PATH):
    print("Stahuji model ruky...")
    urllib.request.urlretrieve(MODEL_URL, MODEL_PATH)


PINCH_ON = 0.4  
PINCH_OFF = 0.6


CONNECTIONS = [
    (0, 1), (1, 2), (2, 3), (3, 4),
    (0, 5), (5, 6), (6, 7), (7, 8),
    (5, 9), (9, 10), (10, 11), (11, 12),
    (9, 13), (13, 14), (14, 15), (15, 16),
    (13, 17), (17, 18), (18, 19), (19, 20),
    (0, 17),
]

options = vision.HandLandmarkerOptions(
    base_options=mp_python.BaseOptions(model_asset_path=MODEL_PATH),
    running_mode=vision.RunningMode.VIDEO,
    num_hands=1,
    min_hand_detection_confidence=0.6,
    min_hand_presence_confidence=0.6,
    min_tracking_confidence=0.6,
)

cap = cv2.VideoCapture(0)
pinching = False
last_ts = 0
sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
ADDR = ("127.0.0.1", 9000)

with vision.HandLandmarker.create_from_options(options) as landmarker:
    while cap.isOpened():
        ok, frame = cap.read()
        if not ok:
            break
        frame = cv2.flip(frame, 1)  # zrcadlo: pohyb doprava = doprava na obrazovce
        h, w = frame.shape[:2]

        rgb = cv2.cvtColor(frame, cv2.COLOR_BGR2RGB)
        mp_image = mp.Image(image_format=mp.ImageFormat.SRGB, data=rgb)

        # časové razítko musí v režimu VIDEO striktně růst
        ts = max(int(time.monotonic() * 1000), last_ts + 1)
        last_ts = ts
        result = landmarker.detect_for_video(mp_image, ts)

        msg = "0 0 0 0"

        if result.hand_landmarks:
            lm = result.hand_landmarks[0]

            def pt(i):
                # x a y jsou normalizované zvlášť, pro vzdálenosti potřebujeme pixely
                return (lm[i].x * w, lm[i].y * h)

            def dist(a, b):
                return math.hypot(a[0] - b[0], a[1] - b[1])

            for a, b in CONNECTIONS:
                cv2.line(frame, tuple(map(int, pt(a))), tuple(map(int, pt(b))), (255, 255, 255), 2)
            for i in range(21):
                cv2.circle(frame, tuple(map(int, pt(i))), 4, (0, 200, 255), -1)

            # velikost ruky = zápěstí (0) až kloub prostředníčku (9)
            palm = dist(pt(0), pt(9))
            ratio = dist(pt(4), pt(8)) / palm  # palec x ukazovák

            if pinching and ratio > PINCH_OFF:
                pinching = False
            elif not pinching and ratio < PINCH_ON:
                pinching = True

            mid = ((pt(4)[0] + pt(8)[0]) / 2, (pt(4)[1] + pt(8)[1]) / 2)
            msg = f"1 {mid[0] / w:.4f} {mid[1] / h:.4f} {1 if pinching else 0}"
            color = (0, 255, 0) if pinching else (0, 0, 255)
            cv2.circle(frame, (int(mid[0]), int(mid[1])), 14, color, 3)
            cv2.putText(
                frame,
                f"ratio {ratio:.2f}  {'PINCH' if pinching else 'open'}",
                (10, 30), cv2.FONT_HERSHEY_SIMPLEX, 0.9, color, 2,
            )
        else:
            pinching = False
            msg = "0 0 0 0"

        sock.sendto(msg.encode(), ADDR)
        cv2.imshow("hand", frame)
        if cv2.waitKey(1) & 0xFF == ord("q"):
            break

cap.release()
cv2.destroyAllWindows()