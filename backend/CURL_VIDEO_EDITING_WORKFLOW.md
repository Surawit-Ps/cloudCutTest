# Linear Video Editor - Complete cURL Workflow

Complete end-to-end workflow for editing a video from project creation through export with effects.

---

## 1. CREATE PROJECT

```bash
curl -X POST http://localhost:3000/projects \
  -H "Content-Type: application/json" \
  -d '{
    "workspace_id": 1,
    "name": "My First Video",
    "description": "Tutorial video",
    "created_by": 1,
    "settings": {
      "resolution": "1920x1080",
      "fps": 30,
      "aspect_ratio": "16:9"
    }
  }'
```

**Response:**
```json
{
  "id": 3,
  "workspace_id": 1,
  "name": "My First Video",
  "description": "Tutorial video",
  "settings": {
    "resolution": "1920x1080",
    "fps": 30,
    "aspect_ratio": "16:9"
  },
  "created_by": 1,
  "created_at": "2026-04-07T11:05:00Z"
}
```

**Store:** `PROJECT_ID=3`

---

## 2. CREATE VIDEO TRACKS

### Create Video Track 1 (V1)
```bash
curl -X POST http://localhost:3000/projects/$PROJECT_ID/tracks \
  -H "Content-Type: application/json" \
  -d '{
    "type": "video",
    "label": "V1",
    "order_index": 0,
    "color": "#FF0000"
  }'
```

**Response:**
```json
{
  "id": 1,
  "project_id": 3,
  "type": "video",
  "label": "V1",
  "order_index": 0,
  "is_locked": false,
  "is_muted": false,
  "color": "#FF0000",
  "created_at": "2026-04-07T11:05:10Z"
}
```

**Store:** `TRACK_V1_ID=1`

### Create Video Track 2 (V2)
```bash
curl -X POST http://localhost:3000/projects/$PROJECT_ID/tracks \
  -H "Content-Type: application/json" \
  -d '{
    "type": "video",
    "label": "V2",
    "order_index": 1,
    "color": "#00FF00"
  }'
```

**Store:** `TRACK_V2_ID=2`

### Create Audio Track (A1)
```bash
curl -X POST http://localhost:3000/projects/$PROJECT_ID/tracks \
  -H "Content-Type: application/json" \
  -d '{
    "type": "audio",
    "label": "A1",
    "order_index": 2,
    "color": "#0000FF"
  }'
```

**Store:** `TRACK_A1_ID=3`

---

## 3. CONFIRM ASSETS (Use pre-existing or upload)

### Confirm Asset 1 (BBB Video)
```bash
curl -X POST http://localhost:3000/assets/confirm-upload \
  -H "Content-Type: application/json" \
  -d '{
    "project_id": '$PROJECT_ID',
    "uploaded_by": 1,
    "type": "video",
    "original_url": "https://www.w3schools.com/html/mov_bbb.mp4",
    "metadata": {
      "duration_ms": 10000,
      "width": 1920,
      "height": 1080,
      "codec": "video/mp4"
    }
  }'
```

**Response:**
```json
{
  "id": 1,
  "project_id": 3,
  "uploaded_by": 1,
  "type": "video",
  "original_url": "https://www.w3schools.com/html/mov_bbb.mp4",
  "status": "ready",
  "metadata": {
    "duration_ms": 10000,
    "width": 1920,
    "height": 1080,
    "codec": "video/mp4"
  },
  "created_at": "2026-04-07T11:05:20Z"
}
```

**Store:** `ASSET_1_ID=1`

### Confirm Asset 2 (Flower Video)
```bash
curl -X POST http://localhost:3000/assets/confirm-upload \
  -H "Content-Type: application/json" \
  -d '{
    "project_id": '$PROJECT_ID',
    "uploaded_by": 1,
    "type": "video",
    "original_url": "https://interactive-examples.mdn.mozilla.net/media/cc0-videos/flower.mp4",
    "metadata": {
      "duration_ms": 8000,
      "width": 1920,
      "height": 1080,
      "codec": "video/mp4"
    }
  }'
```

**Store:** `ASSET_2_ID=2`

---

## 4. CREATE CLIPS

### Clip 1: V1 Track, 0–5000ms (BBB video)
```bash
curl -X POST http://localhost:3000/projects/$PROJECT_ID/clips \
  -H "Content-Type: application/json" \
  -d '{
    "track_id": '$TRACK_V1_ID',
    "asset_id": '$ASSET_1_ID',
    "track_position_ms": 0,
    "in_point_ms": 0,
    "out_point_ms": 5000
  }'
```

**Response:**
```json
{
  "id": 1,
  "track_id": 1,
  "project_id": 3,
  "asset_id": 1,
  "track_position_ms": 0,
  "in_point_ms": 0,
  "out_point_ms": 5000,
  "duration_ms": 5000,
  "transform": {},
  "created_at": "2026-04-07T11:05:30Z"
}
```

**Store:** `CLIP_1_ID=1`

### Clip 2: V1 Track, 5000–10000ms (BBB video continued)
```bash
curl -X POST http://localhost:3000/projects/$PROJECT_ID/clips \
  -H "Content-Type: application/json" \
  -d '{
    "track_id": '$TRACK_V1_ID',
    "asset_id": '$ASSET_1_ID',
    "track_position_ms": 5000,
    "in_point_ms": 5000,
    "out_point_ms": 10000
  }'
```

**Store:** `CLIP_2_ID=2`

### Clip 3: V2 Track, 2000–7000ms (Flower video, offset)
```bash
curl -X POST http://localhost:3000/projects/$PROJECT_ID/clips \
  -H "Content-Type: application/json" \
  -d '{
    "track_id": '$TRACK_V2_ID',
    "asset_id": '$ASSET_2_ID',
    "track_position_ms": 2000,
    "in_point_ms": 0,
    "out_point_ms": 5000
  }'
```

**Store:** `CLIP_3_ID=3`

---

## 5. ADD EFFECTS TO CLIPS

### Add Brightness Effect to Clip 1
```bash
curl -X POST http://localhost:3000/projects/$PROJECT_ID/clips/$CLIP_1_ID/effects \
  -H "Content-Type: application/json" \
  -d '{
    "clip_id": '$CLIP_1_ID',
    "type": "brightness",
    "order_index": 0,
    "params": {
      "value": 1.2
    }
  }'
```

**Response:**
```json
{
  "id": 1,
  "clip_id": 1,
  "type": "brightness",
  "order_index": 0,
  "params": {
    "value": 1.2
  },
  "enabled": true,
  "created_at": "2026-04-07T11:05:40Z"
}
```

**Store:** `EFFECT_1_ID=1`

### Add Contrast Effect to Clip 1
```bash
curl -X POST http://localhost:3000/projects/$PROJECT_ID/clips/$CLIP_1_ID/effects \
  -H "Content-Type: application/json" \
  -d '{
    "clip_id": '$CLIP_1_ID',
    "type": "contrast",
    "order_index": 1,
    "params": {
      "value": 1.1
    }
  }'
```

**Store:** `EFFECT_2_ID=2`

### Add Blur Effect to Clip 2
```bash
curl -X POST http://localhost:3000/projects/$PROJECT_ID/clips/$CLIP_2_ID/effects \
  -H "Content-Type: application/json" \
  -d '{
    "clip_id": '$CLIP_2_ID',
    "type": "blur",
    "order_index": 0,
    "params": {
      "radius": 5
    }
  }'
```

### Add Saturation Effect to Clip 3
```bash
curl -X POST http://localhost:3000/projects/$PROJECT_ID/clips/$CLIP_3_ID/effects \
  -H "Content-Type: application/json" \
  -d '{
    "clip_id": '$CLIP_3_ID',
    "type": "saturation",
    "order_index": 0,
    "params": {
      "value": 1.5
    }
  }'
```

---

## 6. ADD TRANSITIONS BETWEEN CLIPS

### Fade Transition: Clip 1 → Clip 2
```bash
curl -X POST http://localhost:3000/projects/$PROJECT_ID/transitions \
  -H "Content-Type: application/json" \
  -d '{
    "from_clip_id": '$CLIP_1_ID',
    "to_clip_id": '$CLIP_2_ID',
    "type": "fade",
    "duration_ms": 500,
    "params": {
      "easing": "linear"
    }
  }'
```

**Response:**
```json
{
  "id": 1,
  "project_id": 3,
  "from_clip_id": 1,
  "to_clip_id": 2,
  "type": "fade",
  "duration_ms": 500,
  "params": {
    "easing": "linear"
  },
  "created_at": "2026-04-07T11:05:50Z"
}
```

**Store:** `TRANSITION_1_ID=1`

### Dissolve Transition: Clip 1 (V1) → Clip 3 (V2)
```bash
curl -X POST http://localhost:3000/projects/$PROJECT_ID/transitions \
  -H "Content-Type: application/json" \
  -d '{
    "from_clip_id": '$CLIP_1_ID',
    "to_clip_id": '$CLIP_3_ID',
    "type": "dissolve",
    "duration_ms": 700,
    "params": {
      "easing": "ease-in-out"
    }
  }'
```

---

## 7. ADD TEXT OVERLAYS

### Overlay 1: Welcome text (1000–4000ms)
```bash
curl -X POST http://localhost:3000/projects/$PROJECT_ID/text-overlays \
  -H "Content-Type: application/json" \
  -d '{
    "track_position_ms": 1000,
    "duration_ms": 3000,
    "content": "Welcome to My Video!",
    "font_family": "Arial",
    "font_size": 48,
    "font_color": "#FFFFFF",
    "position": {
      "x": 100,
      "y": 200
    },
    "alignment": "center",
    "background_color": "#000000",
    "background_opacity": 0.5,
    "animation": "fade_in"
  }'
```

**Response:**
```json
{
  "id": 1,
  "project_id": 3,
  "track_position_ms": 1000,
  "duration_ms": 3000,
  "content": "Welcome to My Video!",
  "font_family": "Arial",
  "font_size": 48,
  "font_color": "#FFFFFF",
  "position": {
    "x": 100,
    "y": 200
  },
  "alignment": "center",
  "background_color": "#000000",
  "background_opacity": 0.5,
  "animation": "fade_in",
  "created_at": "2026-04-07T11:06:00Z"
}
```

**Store:** `OVERLAY_1_ID=1`

### Overlay 2: Subscribe text (4000–7000ms)
```bash
curl -X POST http://localhost:3000/projects/$PROJECT_ID/text-overlays \
  -H "Content-Type: application/json" \
  -d '{
    "track_position_ms": 4000,
    "duration_ms": 3000,
    "content": "Don'\''t forget to subscribe!",
    "font_family": "Verdana",
    "font_size": 32,
    "font_color": "#FFFF00",
    "position": {
      "x": 50,
      "y": 500
    },
    "alignment": "left",
    "background_color": null,
    "background_opacity": 0,
    "animation": "slide_in"
  }'
```

---

## 8. MODIFY CLIPS (PATCH)

### Update Clip Transform (scale, position, rotation, opacity)
```bash
curl -X PATCH http://localhost:3000/projects/$PROJECT_ID/clips/$CLIP_1_ID \
  -H "Content-Type: application/json" \
  -d '{
    "transform": {
      "x": 50,
      "y": 100,
      "scale": 1.1,
      "rotation": 5,
      "opacity": 0.9
    }
  }'
```

### Move Clip to Different Position
```bash
curl -X PATCH http://localhost:3000/projects/$PROJECT_ID/clips/$CLIP_2_ID \
  -H "Content-Type: application/json" \
  -d '{
    "track_position_ms": 6000
  }'
```

### Trim Clip (Change In/Out Points)
```bash
curl -X PATCH http://localhost:3000/projects/$PROJECT_ID/clips/$CLIP_3_ID \
  -H "Content-Type: application/json" \
  -d '{
    "in_point_ms": 500,
    "out_point_ms": 4500
  }'
```

---

## 9. SPLIT CLIP

### Split Clip 1 at 2500ms
```bash
curl -X POST http://localhost:3000/projects/$PROJECT_ID/clips/$CLIP_1_ID/split \
  -H "Content-Type: application/json" \
  -d '{
    "split_time_ms": 2500
  }'
```

**Response:**
```json
{
  "left": {
    "id": 1,
    "track_id": 1,
    "project_id": 3,
    "asset_id": 1,
    "track_position_ms": 0,
    "in_point_ms": 0,
    "out_point_ms": 2500,
    "duration_ms": 2500,
    "transform": {}
  },
  "right": {
    "id": 4,
    "track_id": 1,
    "project_id": 3,
    "asset_id": 1,
    "track_position_ms": 2500,
    "in_point_ms": 2500,
    "out_point_ms": 5000,
    "duration_ms": 2500,
    "transform": {}
  }
}
```

---

## 10. UPDATE EFFECTS

### Update Brightness Value
```bash
curl -X PATCH http://localhost:3000/projects/$PROJECT_ID/clips/$CLIP_1_ID/effects/$EFFECT_1_ID \
  -H "Content-Type: application/json" \
  -d '{
    "params": {
      "value": 1.5
    }
  }'
```

### Disable Effect (Keep in stack but don't apply)
```bash
curl -X PATCH http://localhost:3000/projects/$PROJECT_ID/clips/$CLIP_1_ID/effects/$EFFECT_2_ID \
  -H "Content-Type: application/json" \
  -d '{
    "enabled": false
  }'
```

### Delete Effect
```bash
curl -X DELETE http://localhost:3000/projects/$PROJECT_ID/clips/$CLIP_1_ID/effects/$EFFECT_1_ID
```

---

## 11. UPDATE TEXT OVERLAY

### Modify Text Content
```bash
curl -X PATCH http://localhost:3000/projects/$PROJECT_ID/text-overlays/$OVERLAY_1_ID \
  -H "Content-Type: application/json" \
  -d '{
    "content": "Welcome to My Awesome Video!",
    "font_size": 56,
    "font_color": "#FF00FF"
  }'
```

---

## 12. UPDATE TRANSITION

### Modify Transition Duration and Easing
```bash
curl -X PATCH http://localhost:3000/projects/$PROJECT_ID/transitions/$TRANSITION_1_ID \
  -H "Content-Type: application/json" \
  -d '{
    "duration_ms": 800,
    "params": {
      "easing": "ease-out"
    }
  }'
```

---

## 13. DELETE ELEMENTS

### Delete Text Overlay
```bash
curl -X DELETE http://localhost:3000/projects/$PROJECT_ID/text-overlays/$OVERLAY_1_ID
```

### Delete Transition
```bash
curl -X DELETE http://localhost:3000/projects/$PROJECT_ID/transitions/$TRANSITION_1_ID
```

### Delete Clip
```bash
curl -X DELETE http://localhost:3000/projects/$PROJECT_ID/clips/$CLIP_1_ID
```

### Delete Track
```bash
curl -X DELETE http://localhost:3000/projects/$PROJECT_ID/tracks/$TRACK_V1_ID
```

---

## 14. LIST ALL ELEMENTS

### List Tracks
```bash
curl http://localhost:3000/projects/$PROJECT_ID/tracks
```

### List Clips
```bash
curl http://localhost:3000/projects/$PROJECT_ID/clips
```

### List Clip Effects
```bash
curl http://localhost:3000/projects/$PROJECT_ID/clips/$CLIP_1_ID/effects
```

### List Transitions
```bash
curl http://localhost:3000/projects/$PROJECT_ID/transitions
```

### List Text Overlays
```bash
curl http://localhost:3000/projects/$PROJECT_ID/text-overlays
```

---

## 15. CREATE EXPORT JOB

### Export to MP4 (1080p, High Quality)
```bash
curl -X POST http://localhost:3000/projects/$PROJECT_ID/exports \
  -H "Content-Type: application/json" \
  -d '{
    "requested_by": 1,
    "format": "mp4",
    "resolution": "1080p",
    "quality": "high",
    "idempotency_key": "export-project-'$PROJECT_ID'-v1"
  }'
```

**Response:**
```json
{
  "id": 1,
  "project_id": 3,
  "requested_by": 1,
  "format": "mp4",
  "resolution": "1080p",
  "quality": "high",
  "status": "queued",
  "progress_percent": 0,
  "output_url": null,
  "output_file_size": null,
  "started_at": null,
  "completed_at": null,
  "expires_at": null,
  "error_message": null,
  "idempotency_key": "export-project-3-v1",
  "created_at": "2026-04-07T11:06:10Z"
}
```

**Store:** `EXPORT_JOB_ID=1`

### List Export Jobs
```bash
curl http://localhost:3000/projects/$PROJECT_ID/exports
```

### Get Export Job Status
```bash
curl http://localhost:3000/exports/$EXPORT_JOB_ID
```

### Cancel Export Job
```bash
curl -X DELETE http://localhost:3000/exports/$EXPORT_JOB_ID
```

---

## Complete Bash Script Example

Save as `edit_video.sh`:

```bash
#!/bin/bash
set -e

BASE_URL="http://localhost:3000"

# 1. Create project
PROJECT=$(curl -s -X POST $BASE_URL/projects \
  -H "Content-Type: application/json" \
  -d '{
    "workspace_id": 1,
    "name": "Script Video",
    "created_by": 1,
    "settings": {"resolution": "1920x1080", "fps": 30}
  }')
PROJECT_ID=$(echo $PROJECT | jq -r '.id')
echo "✓ Created project: $PROJECT_ID"

# 2. Create tracks
TRACK_V1=$(curl -s -X POST $BASE_URL/projects/$PROJECT_ID/tracks \
  -H "Content-Type: application/json" \
  -d '{"type": "video", "label": "V1", "order_index": 0, "color": "#FF0000"}')
TRACK_V1_ID=$(echo $TRACK_V1 | jq -r '.id')
echo "✓ Created track V1: $TRACK_V1_ID"

# 3. Confirm assets
ASSET_1=$(curl -s -X POST $BASE_URL/assets/confirm-upload \
  -H "Content-Type: application/json" \
  -d "{\"project_id\": $PROJECT_ID, \"uploaded_by\": 1, \"type\": \"video\", \"original_url\": \"https://www.w3schools.com/html/mov_bbb.mp4\", \"metadata\": {\"duration_ms\": 10000}}")
ASSET_1_ID=$(echo $ASSET_1 | jq -r '.id')
echo "✓ Confirmed asset: $ASSET_1_ID"

# 4. Create clip
CLIP_1=$(curl -s -X POST $BASE_URL/projects/$PROJECT_ID/clips \
  -H "Content-Type: application/json" \
  -d "{\"track_id\": $TRACK_V1_ID, \"asset_id\": $ASSET_1_ID, \"track_position_ms\": 0, \"in_point_ms\": 0, \"out_point_ms\": 5000}")
CLIP_1_ID=$(echo $CLIP_1 | jq -r '.id')
echo "✓ Created clip: $CLIP_1_ID"

# 5. Add effect
EFFECT=$(curl -s -X POST $BASE_URL/projects/$PROJECT_ID/clips/$CLIP_1_ID/effects \
  -H "Content-Type: application/json" \
  -d "{\"clip_id\": $CLIP_1_ID, \"type\": \"brightness\", \"order_index\": 0, \"params\": {\"value\": 1.2}}")
EFFECT_ID=$(echo $EFFECT | jq -r '.id')
echo "✓ Added effect: $EFFECT_ID"

# 6. Create export
EXPORT=$(curl -s -X POST $BASE_URL/projects/$PROJECT_ID/exports \
  -H "Content-Type: application/json" \
  -d "{\"requested_by\": 1, \"format\": \"mp4\", \"resolution\": \"1080p\", \"quality\": \"high\"}")
EXPORT_ID=$(echo $EXPORT | jq -r '.id')
echo "✓ Created export job: $EXPORT_ID"

echo ""
echo "Project: $PROJECT_ID"
echo "Track: $TRACK_V1_ID"
echo "Asset: $ASSET_1_ID"
echo "Clip: $CLIP_1_ID"
echo "Effect: $EFFECT_ID"
echo "Export: $EXPORT_ID"
```

Run with:
```bash
chmod +x edit_video.sh
./edit_video.sh
```

---

## Summary of Workflow

1. **Create Project** → Get PROJECT_ID
2. **Create Tracks** (Video/Audio) → Get TRACK_IDs
3. **Confirm Assets** → Get ASSET_IDs
4. **Create Clips** → Get CLIP_IDs
5. **Add Effects** to Clips → Get EFFECT_IDs
6. **Add Transitions** between Clips → Get TRANSITION_IDs
7. **Add Text Overlays** → Get OVERLAY_IDs
8. **Modify/Update** any element (PATCH)
9. **Split Clips** if needed
10. **Export** the final video

All changes persist to the database and can be edited, previewed, and re-exported!
