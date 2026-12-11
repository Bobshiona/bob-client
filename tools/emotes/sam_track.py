#!/usr/bin/env python3
"""3D body from SAM 3D Body (Meta, SAM License) for a dance's window, written
as MediaPipe-layout world landmarks that video_to_emote.py --worlds takes in
place of MediaPipe's own depth. The person box comes from the MediaPipe pose
cache; axes and scale are matched to MediaPipe's on the same frames, so the
retarget sees the same conventions with better 3D.

Run with the SAM 3D Body environment's Python. One clip:
  sam_track.py VIDEO --cache VIDEO.pose-auto.npz --start 12 --end 18 --out sam.npz \\
      --sam-root sam-3d-body --ckpt model.ckpt --mhr mhr_model.pt
Many clips with one model load (a JSON list of {video, cache, start, end, out}):
  sam_track.py --jobs jobs.json --sam-root ... --ckpt ... --mhr ...
On Apple silicon it runs on the GPU (--device mps, the default), many frames
per pass (--batch).
"""
import argparse
import itertools
import json
import os
import sys
import time

import cv2
import numpy as np

# MediaPipe landmark <- MHR70 keypoint (the order MHR70_TO_OPENPOSE uses:
# hips 9/10, knees 11/12, ankles 13/14, toes and heels 15-20, right wrist
# 41, left wrist 62).
MAP = {0: 0, 2: 1, 5: 2, 7: 3, 8: 4, 11: 5, 12: 6, 13: 7, 14: 8, 15: 62, 16: 41,
       23: 9, 24: 10, 25: 11, 26: 12, 27: 13, 28: 14, 29: 17, 30: 20, 31: 15, 32: 18}
COPY = {1: 2, 3: 2, 4: 5, 6: 5, 9: 0, 10: 0, 17: 15, 19: 15, 21: 15, 18: 16, 20: 16, 22: 16}
BODY = [11, 12, 13, 14, 15, 16, 23, 24, 25, 26, 27, 28, 0]


def to_mediapipe(kp):
    w = np.full((33, 3), np.nan)
    for m, k in MAP.items():
        w[m] = kp[k]
    for m, k in COPY.items():
        w[m] = w[k]
    return w - (w[23] + w[24]) / 2


def infer_many(est, torch, rgbs, boxes, device):
    """One forward pass for many frames: each frame's person crop goes in as
    one "person" of a single batch (every crop carries its own image), so
    the GPU runs them together. Same as process_one_image, frame by frame."""
    from torch.utils.data import default_collate
    from sam_3d_body.utils.dist import recursive_to
    height, width = rgbs[0].shape[:2]
    items = []
    for rgb, box in zip(rgbs, boxes):
        items.append(est.transform({
            'img': rgb, 'bbox': box, 'bbox_format': 'xyxy',
            'mask': np.zeros((height, width, 1), dtype=np.uint8),
            'mask_score': np.array(0.0, dtype=np.float32)}))
    batch = default_collate(items)
    for key in ['img', 'img_size', 'ori_img_size', 'bbox_center', 'bbox_scale', 'bbox',
                'affine_trans', 'mask', 'mask_score']:
        if key in batch:
            batch[key] = batch[key].unsqueeze(0).float()
    batch['mask'] = batch['mask'].unsqueeze(2)
    batch['person_valid'] = torch.ones((1, len(items)))
    focal = (height ** 2 + width ** 2) ** 0.5
    batch['cam_int'] = torch.tensor([[[focal, 0, width / 2.0], [0, focal, height / 2.0], [0, 0, 1]]]).to(batch['img'])
    batch = recursive_to(batch, device.type)
    est.model._initialize_batch(batch)
    out = est.model.run_inference(rgbs[0], batch, inference_type='body',
                                  transform_hand=est.transform_hand,
                                  thresh_wrist_angle=est.thresh_wrist_angle)
    kp = out['mhr']['pred_keypoints_3d']
    return kp.float().cpu().numpy() if hasattr(kp, 'cpu') else np.asarray(kp, dtype=float)


def track(est, torch, job, step, half, device, size=16):
    data = np.load(job['cache'])
    images, mp_worlds, fps = data['images'], data['worlds'], float(data['fps'])
    n = len(mp_worlds)
    a, b = max(0, int(job['start'] * fps)), min(n, int(job['end'] * fps) + 1)
    cap = cv2.VideoCapture(job['video'])
    cap.set(cv2.CAP_PROP_POS_FRAMES, a)
    width, height = cap.get(cv2.CAP_PROP_FRAME_WIDTH), cap.get(cv2.CAP_PROP_FRAME_HEIGHT)
    kp70 = {}
    todo = []

    def flush():
        if todo:
            with torch.no_grad(), torch.autocast(device.type, dtype=torch.float16, enabled=half):
                kps = infer_many(est, torch, [t[1] for t in todo], [t[2] for t in todo], device)
            for (f, _, _), kp in zip(todo, kps):
                kp70[f] = np.asarray(kp, dtype=float)
            todo.clear()

    for f in range(a, b):
        ok, bgr = cap.read()
        if not ok:
            break
        if (f - a) % step and f != b - 1:
            continue
        pts = images[f]
        vis = pts[:, 3] > 0.3 if pts.shape[1] > 3 else np.isfinite(pts[:, 0])
        if vis.sum() < 8:
            continue
        xs, ys = pts[vis, 0] * width, pts[vis, 1] * height
        cx, cy = (xs.min() + xs.max()) / 2, (ys.min() + ys.max()) / 2
        r = max(xs.max() - xs.min(), ys.max() - ys.min()) * 0.62
        box = np.array([cx - r, cy - r, cx + r, cy + r])
        todo.append((f, cv2.cvtColor(bgr, cv2.COLOR_BGR2RGB), box))
        if len(todo) == size:
            flush()
    flush()
    if len(kp70) < 2:
        raise SystemExit(f"no frames in {job['video']}")

    # Match MediaPipe's axes (sign per axis) and scale on the sampled frames.
    keys = sorted(kp70)
    raw = np.stack([to_mediapipe(kp70[k]) for k in keys])
    mp_all = mp_worlds - (mp_worlds[:, 23:24] + mp_worlds[:, 24:25]) / 2
    mp_keys = mp_all[keys]
    err, signs = min((np.nanmean(np.abs((raw * np.array(s))[:, BODY] - mp_keys[:, BODY])), s)
                     for s in itertools.product((1, -1), repeat=3))
    raw = raw * np.array(signs)
    sw_sam = np.nanmedian(np.linalg.norm(raw[:, 11] - raw[:, 12], axis=1))
    sw_mp = np.nanmedian(np.linalg.norm(mp_keys[:, 11] - mp_keys[:, 12], axis=1))
    raw *= sw_mp / max(sw_sam, 1e-6)

    # Between samples: SAM's pose, eased linearly, plus MediaPipe's own
    # motion away from its straight line between the same samples (in the
    # image plane only; MediaPipe's depth is what SAM replaces). The pose
    # comes from SAM, the frame-to-frame detail from MediaPipe.
    sam = np.full((n, 33, 3), np.nan)
    for (lo, ra), (hi, rb) in zip(zip(keys, raw), zip(keys[1:], raw[1:])):
        for f in range(lo, hi + 1):
            t = (f - lo) / (hi - lo)
            detail = mp_all[f] - (mp_all[lo] * (1 - t) + mp_all[hi] * t)
            detail[:, 2] = 0.0
            sam[f] = ra * (1 - t) + rb * t + np.nan_to_num(detail)
    mask = np.zeros(n, bool)
    mask[keys[0]:keys[-1] + 1] = True
    np.savez_compressed(job['out'], worlds=sam, mask=mask, kp70_frames=np.array(keys),
                        kp70=np.stack([kp70[k] for k in keys]))
    return len(keys), float(err)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('video', nargs='?')
    ap.add_argument('--cache')
    ap.add_argument('--start', type=float)
    ap.add_argument('--end', type=float)
    ap.add_argument('--out')
    ap.add_argument('--jobs', help='a JSON list of {video, cache, start, end, out}')
    ap.add_argument('--sam-root', required=True)
    ap.add_argument('--ckpt', required=True)
    ap.add_argument('--mhr', required=True)
    ap.add_argument('--step', type=int, default=4, help='SAM on every Nth frame')
    ap.add_argument('--device', default='mps')
    ap.add_argument('--half', action='store_true', help='half precision on the GPU (no faster on M5)')
    ap.add_argument('--batch', type=int, default=16, help='frames per GPU pass')
    args = ap.parse_args()
    jobs = json.load(open(args.jobs)) if args.jobs else [
        {'video': args.video, 'cache': args.cache, 'start': args.start, 'end': args.end, 'out': args.out}]

    sys.path.insert(0, args.sam_root)
    import torch
    if args.device == 'mps' and not torch.backends.mps.is_available():
        args.device = 'cpu'
    # The SAM 3D Body copy reads its device from here (upstream is CUDA-only).
    os.environ['SAM_DEVICE'] = args.device
    os.environ.setdefault('PYTORCH_ENABLE_MPS_FALLBACK', '1')
    from sam_3d_body import SAM3DBodyEstimator, load_sam_3d_body

    if args.device == 'mps' and not torch.backends.mps.is_available():
        args.device = 'cpu'
    device = torch.device(args.device)
    model, cfg = load_sam_3d_body(args.ckpt, device=device, mhr_path=args.mhr)
    est = SAM3DBodyEstimator(sam_3d_body_model=model, model_cfg=cfg)
    half = device.type == 'mps' and args.half
    for job in jobs:
        t0 = time.time()
        frames, err = track(est, torch, job, args.step, half, device, args.batch)
        print(f"SAM_TRACK {job['out']} frames {frames} err {err:.4f} {time.time() - t0:.1f}s", flush=True)


if __name__ == '__main__':
    main()
