# วิดีโอเอดิเตอร์เชิงเส้น - คู่มือ cURL ภาษาไทย

ขั้นตอนการแก้ไขวิดีโอจากการสร้างโปรเจกต์ไปจนถึงการส่งออกด้วยเอฟเฟกต์

---

## 1. สร้างโปรเจกต์

```bash
curl -X POST http://localhost:3000/projects \
  -H "Content-Type: application/json" \
  -d '{
    "workspace_id": 1,
    "name": "วิดีโอตัวอย่างแรก",
    "description": "วิดีโอสอนการใช้งาน",
    "created_by": 1,
    "settings": {
      "resolution": "1920x1080",
      "fps": 30,
      "aspect_ratio": "16:9"
    }
  }'
```

**ผลตอบแวน:**
```json
{
  "id": 3,
  "workspace_id": 1,
  "name": "วิดีโอตัวอย่างแรก",
  "description": "วิดีโอสอนการใช้งาน",
  "settings": {
    "resolution": "1920x1080",
    "fps": 30,
    "aspect_ratio": "16:9"
  },
  "created_by": 1,
  "created_at": "2026-04-07T11:05:00Z"
}
```

**เก็บไว้:** `PROJECT_ID=3`

---

## 2. สร้างแทร็ก (Track)

### สร้างแทร็กวิดีโอ 1 (V1)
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

**ผลตอบแวน:**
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

**เก็บไว้:** `TRACK_V1_ID=4`

### สร้างแทร็กวิดีโอ 2 (V2)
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

**เก็บไว้:** `TRACK_V2_ID=4`

### สร้างแทร็กเสียง (A1)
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

**เก็บไว้:** `TRACK_A1_ID=6`

---

## 3. ยืนยันสินทรัพย์ (Assets)

### ยืนยันวิดีโอที่ 1 (BBB Video)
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

**ผลตอบแวน:**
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

**เก็บไว้:** `ASSET_1_ID=4`

### ยืนยันวิดีโอที่ 5 (ดอกไม้)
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

**เก็บไว้:** `ASSET_2_ID=5`

---

## 4. สร้าง Clips (ส่วนของวิดีโอ)

### Clip 1: แทร็ก V1 ช่วง 0–5000ms (วิดีโอ BBB)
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

**ผลตอบแวน:**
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

**เก็บไว้:** `CLIP_1_ID=7`

### Clip 2: แทร็ก V1 ช่วง 5000–10000ms (แอนิเมชั่นต่อ)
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

**เก็บไว้:** `CLIP_2_ID=8`

### Clip 3: แทร็ก V2 ช่วง 2000–7000ms (วิดีโอดอกไม้ที่ชดเชย)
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

**เก็บไว้:** `CLIP_3_ID=9`

---

## 5. เพิ่มเอฟเฟกต์ (Effects)

### เพิ่มเอฟเฟกต์ความสว่าง (Brightness) ให้กับ Clip 1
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

**ผลตอบแวน:**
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

**เก็บไว้:** `EFFECT_1_ID=13`

### เพิ่มเอฟเฟกต์คอนทราสต์ (Contrast) ให้กับ Clip 1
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

**เก็บไว้:** `EFFECT_2_ID=14`

### เพิ่มเอฟเฟกต์การเบลอ (Blur) ให้กับ Clip 2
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

### เพิ่มเอฟเฟกต์ความอิ่มสี (Saturation) ให้กับ Clip 3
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

## 6. เพิ่มการเปลี่ยนภาพ (Transitions)

### การจางหายไป (Fade) ระหว่าง Clip 1 → Clip 2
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

**ผลตอบแวน:**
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

**เก็บไว้:** `TRANSITION_1_ID=5`

### การละลาย (Dissolve) ระหว่าง Clip 1 (V1) → Clip 3 (V2)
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

## 7. เพิ่มข้อความบนวิดีโอ (Text Overlays)

### ข้อความต้อนรับ (1000–4000ms)
```bash
curl -X POST http://localhost:3000/projects/$PROJECT_ID/text-overlays \
  -H "Content-Type: application/json" \
  -d '{
    "track_position_ms": 1000,
    "duration_ms": 3000,
    "content": "ยินดีต้อนรับสู่วิดีโอของฉัน!",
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

**ผลตอบแวน:**
```json
{
  "id": 1,
  "project_id": 3,
  "track_position_ms": 1000,
  "duration_ms": 3000,
  "content": "ยินดีต้อนรับสู่วิดีโอของฉัน!",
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

**เก็บไว้:** `OVERLAY_1_ID=3`

### ข้อความสมัครสมาชิก (4000–7000ms)
```bash
curl -X POST http://localhost:3000/projects/$PROJECT_ID/text-overlays \
  -H "Content-Type: application/json" \
  -d '{
    "track_position_ms": 4000,
    "duration_ms": 3000,
    "content": "อย่าลืมสมัครสมาชิก!",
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

## 8. แก้ไข Clips

### อัปเดตการแปลงรูป (Transform) - ขนาด ตำแหน่ง การหมุน ความโปร่งใส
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

### ย้าย Clip ไปยังตำแหน่งอื่น
```bash
curl -X PATCH http://localhost:3000/projects/$PROJECT_ID/clips/$CLIP_2_ID \
  -H "Content-Type: application/json" \
  -d '{
    "track_position_ms": 6000
  }'
```

### ตัดแต่งส่วน Clip (เปลี่ยนจุดเข้าและออก)
```bash
curl -X PATCH http://localhost:3000/projects/$PROJECT_ID/clips/$CLIP_3_ID \
  -H "Content-Type: application/json" \
  -d '{
    "in_point_ms": 500,
    "out_point_ms": 4500
  }'
```

---

## 9. แบ่ง Clip

### แบ่ง Clip 1 ที่ 2500ms
```bash
curl -X POST http://localhost:3000/projects/$PROJECT_ID/clips/$CLIP_1_ID/split \
  -H "Content-Type: application/json" \
  -d '{
    "split_time_ms": 2500
  }'
```

**ผลตอบแวน:**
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

## 10. อัปเดตเอฟเฟกต์

### อัปเดตค่าความสว่าง
```bash
curl -X PATCH http://localhost:3000/projects/$PROJECT_ID/clips/$CLIP_1_ID/effects/$EFFECT_1_ID \
  -H "Content-Type: application/json" \
  -d '{
    "params": {
      "value": 1.5
    }
  }'
```

### ปิดใช้งานเอฟเฟกต์ (เก็บไว้แต่ไม่ใช้)
```bash
curl -X PATCH http://localhost:3000/projects/$PROJECT_ID/clips/$CLIP_1_ID/effects/$EFFECT_2_ID \
  -H "Content-Type: application/json" \
  -d '{
    "enabled": false
  }'
```

### ลบเอฟเฟกต์
```bash
curl -X DELETE http://localhost:3000/projects/$PROJECT_ID/clips/$CLIP_1_ID/effects/$EFFECT_1_ID
```

---

## 11. อัปเดตข้อความบนวิดีโอ

### แก้ไขเนื้อหาข้อความ
```bash
curl -X PATCH http://localhost:3000/projects/$PROJECT_ID/text-overlays/$OVERLAY_1_ID \
  -H "Content-Type: application/json" \
  -d '{
    "content": "ยินดีต้อนรับสู่วิดีโอที่ยอดเยี่ยมของฉัน!",
    "font_size": 56,
    "font_color": "#FF00FF"
  }'
```

---

## 12. อัปเดตการเปลี่ยนภาพ

### แก้ไขระยะเวลาและการเคลื่อนไหว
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

## 13. ลบองค์ประกอบต่างๆ

### ลบข้อความบนวิดีโอ
```bash
curl -X DELETE http://localhost:3000/projects/$PROJECT_ID/text-overlays/$OVERLAY_1_ID
```

### ลบการเปลี่ยนภาพ
```bash
curl -X DELETE http://localhost:3000/projects/$PROJECT_ID/transitions/$TRANSITION_1_ID
```

### ลบ Clip
```bash
curl -X DELETE http://localhost:3000/projects/$PROJECT_ID/clips/$CLIP_1_ID
```

### ลบแทร็ก
```bash
curl -X DELETE http://localhost:3000/projects/$PROJECT_ID/tracks/$TRACK_V1_ID
```

---

## 14. ดูรายการสมาชิก

### ดูแทร็กทั้งหมด
```bash
curl http://localhost:3000/projects/$PROJECT_ID/tracks
```

### ดู Clips ทั้งหมด
```bash
curl http://localhost:3000/projects/$PROJECT_ID/clips
```

### ดูเอฟเฟกต์ของ Clip
```bash
curl http://localhost:3000/projects/$PROJECT_ID/clips/$CLIP_1_ID/effects
```

### ดูการเปลี่ยนภาพ
```bash
curl http://localhost:3000/projects/$PROJECT_ID/transitions
```

### ดูข้อความบนวิดีโอ
```bash
curl http://localhost:3000/projects/$PROJECT_ID/text-overlays
```

---

## 15. สร้างงานส่งออก (Export)

### ส่งออกเป็น MP4 (1080p คุณภาพสูง)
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

**ผลตอบแวน:**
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

**เก็บไว้:** `EXPORT_JOB_ID=1`

### ดูรายการงานส่งออก
```bash
curl http://localhost:3000/projects/$PROJECT_ID/exports
```

### ดูสถานะงานส่งออก
```bash
curl http://localhost:3000/exports/$EXPORT_JOB_ID
```

### ยกเลิกงานส่งออก
```bash
curl -X DELETE http://localhost:3000/exports/$EXPORT_JOB_ID
```

---

## สคริปต์ Bash ที่สมบูรณ์

บันทึกเป็น `edit_video.sh`:

```bash
#!/bin/bash
set -e

BASE_URL="http://localhost:3000"

# 1. สร้างโปรเจกต์
PROJECT=$(curl -s -X POST $BASE_URL/projects \
  -H "Content-Type: application/json" \
  -d '{
    "workspace_id": 1,
    "name": "วิดีโอสคริปต์",
    "created_by": 1,
    "settings": {"resolution": "1920x1080", "fps": 30}
  }')
PROJECT_ID=$(echo $PROJECT | jq -r '.id')
echo "✓ สร้างโปรเจกต์: $PROJECT_ID"

# 2. สร้างแทร็ก
TRACK_V1=$(curl -s -X POST $BASE_URL/projects/$PROJECT_ID/tracks \
  -H "Content-Type: application/json" \
  -d '{"type": "video", "label": "V1", "order_index": 0, "color": "#FF0000"}')
TRACK_V1_ID=$(echo $TRACK_V1 | jq -r '.id')
echo "✓ สร้างแทร็ก V1: $TRACK_V1_ID"

# 3. ยืนยันสินทรัพย์
ASSET_1=$(curl -s -X POST $BASE_URL/assets/confirm-upload \
  -H "Content-Type: application/json" \
  -d "{\"project_id\": $PROJECT_ID, \"uploaded_by\": 1, \"type\": \"video\", \"original_url\": \"https://www.w3schools.com/html/mov_bbb.mp4\", \"metadata\": {\"duration_ms\": 10000}}")
ASSET_1_ID=$(echo $ASSET_1 | jq -r '.id')
echo "✓ ยืนยันสินทรัพย์: $ASSET_1_ID"

# 4. สร้าง Clip
CLIP_1=$(curl -s -X POST $BASE_URL/projects/$PROJECT_ID/clips \
  -H "Content-Type: application/json" \
  -d "{\"track_id\": $TRACK_V1_ID, \"asset_id\": $ASSET_1_ID, \"track_position_ms\": 0, \"in_point_ms\": 0, \"out_point_ms\": 5000}")
CLIP_1_ID=$(echo $CLIP_1 | jq -r '.id')
echo "✓ สร้าง Clip: $CLIP_1_ID"

# 5. เพิ่มเอฟเฟกต์
EFFECT=$(curl -s -X POST $BASE_URL/projects/$PROJECT_ID/clips/$CLIP_1_ID/effects \
  -H "Content-Type: application/json" \
  -d "{\"clip_id\": $CLIP_1_ID, \"type\": \"brightness\", \"order_index\": 0, \"params\": {\"value\": 1.2}}")
EFFECT_ID=$(echo $EFFECT | jq -r '.id')
echo "✓ เพิ่มเอฟเฟกต์: $EFFECT_ID"

# 6. สร้างงานส่งออก
EXPORT=$(curl -s -X POST $BASE_URL/projects/$PROJECT_ID/exports \
  -H "Content-Type: application/json" \
  -d "{\"requested_by\": 1, \"format\": \"mp4\", \"resolution\": \"1080p\", \"quality\": \"high\"}")
EXPORT_ID=$(echo $EXPORT | jq -r '.id')
echo "✓ สร้างงานส่งออก: $EXPORT_ID"

echo ""
echo "โปรเจกต์: $PROJECT_ID"
echo "แทร็ก: $TRACK_V1_ID"
echo "สินทรัพย์: $ASSET_1_ID"
echo "Clip: $CLIP_1_ID"
echo "เอฟเฟกต์: $EFFECT_ID"
echo "งานส่งออก: $EXPORT_ID"
```

รันด้วย:
```bash
chmod +x edit_video.sh
./edit_video.sh
```

---

## สรุปขั้นตอนการทำงาน

1. **สร้างโปรเจกต์** → ได้ PROJECT_ID
2. **สร้างแทร็ก** (วิดีโอ/เสียง) → ได้ TRACK_IDs
3. **ยืนยันสินทรัพย์** → ได้ ASSET_IDs
4. **สร้าง Clips** → ได้ CLIP_IDs
5. **เพิ่มเอฟเฟกต์** ให้กับ Clips → ได้ EFFECT_IDs
6. **เพิ่มการเปลี่ยนภาพ** ระหว่าง Clips → ได้ TRANSITION_IDs
7. **เพิ่มข้อความบนวิดีโอ** → ได้ OVERLAY_IDs
8. **แก้ไข/อัปเดต** องค์ประกอบใดๆ (PATCH)
9. **แบ่ง Clips** หากต้องการ
10. **ส่งออก** วิดีโอขั้นสุดท้าย

การเปลี่ยนแปลงทั้งหมดจะถูกบันทึกในฐานข้อมูล และสามารถแก้ไข ดูตัวอย่าง และส่งออกใหม่ได้!
