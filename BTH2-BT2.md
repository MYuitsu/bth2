# BTH2 - BT2: Làm sạch dữ liệu và trực quan hóa

## 1. Mô tả dữ liệu
- Nguồn: `survey.csv`
- Số dòng ban đầu: 100
- Cột: `id`, `age`, `gender`, `score`, `hours_study`

## 2. Làm sạch dữ liệu
Thực hiện bằng Python (`clean_visualize.py`) với các bước:
- Chuẩn hóa tên cột và giá trị giới tính (title case, loại giá trị rỗng).
- Ép kiểu số cho `age`, `score`, `hours_study`.
- Loại bỏ dòng thiếu dữ liệu bắt buộc (3 dòng).
- Loại bỏ dòng trùng lặp theo `age`, `gender`, `score`, `hours_study` (43 dòng).

Kết quả: còn 54 dòng sạch, lưu tại `survey_cleaned.csv`.

## 3. Trực quan hóa
Hai biểu đồ được tạo từ dữ liệu đã làm sạch:
1) Biểu đồ cột điểm trung bình theo giới tính: `images/avg_score_by_gender.png`
2) Biểu đồ đường điểm trung bình theo số giờ học (làm tròn 0.1): `images/avg_score_by_hours.png`

Minh họa:

![Biểu đồ cột điểm trung bình theo giới tính](images/avg_score_by_gender.png)

![Biểu đồ đường điểm trung bình theo số giờ học](images/avg_score_by_hours.png)

## 4. Nhận xét chính
1) Điểm trung bình nhóm Female cao hơn nhóm Male khoảng 5,8 điểm (84,7 so với 79,0).
2) Điểm và số giờ học có mối liên hệ đồng biến mạnh (hệ số tương quan ~0,94), giờ học tăng thì điểm trung bình tăng rõ.
