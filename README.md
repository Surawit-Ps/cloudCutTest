1

ทำไมเลือก normalize / denormalize ในส่วนที่เลือก?

รองรับ 1 to many , many to many

query ได้ง่าย

ไม่ต้อง join

ลด table

Soft delete strategy — cascade delete ทำงานอย่างไร?

ถ้าตัวหลัก update delete_at ตัวอื่นก็จะ update delete_at ไปด้วย
ทำไม clip position เก็บเป็น track_position_ms แทน relative-to-previous-clip?

ละเอียดมากกว่า
ประมาณ storage: 1,000 users × 10 projects × 30 clips → กี่ rows ต่อตาราง? = ~2M rows

2

ทำไม cursor-based pagination แทน offset-based?

scale ได้ดี
รองรับ realtimeUI
ถ้า API ต้อง breaking change จะจัดการ versioning อย่างไร?

ไม่ทำ client พัง
about the this test project นี้ยังต้องปรับปรุงอีกมาก โดยเริ่มต้นจากความรู้ในการสร้าง video editor ที่ยังต้องศึกษาเพิ่มเติม rust fundamental ที่ต้องฝึกต่อไป

***ปัญหาจากโปรเจคนี้ที่กำลังเกิดขึ้น**

frontend ทำได้แค้ monitor video ที่ edit แล้วเท่านั้น
export video เกิด error จาก ffmpeg อยู่บ่อยครั้ง
blind edit เพราะ frontend ยังไม่สมบูรณ์
