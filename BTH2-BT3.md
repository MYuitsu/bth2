# BTH2 - BT3: Phát hiện mẫu và giải thích

## 1. Dữ liệu sử dụng
- Nguồn: World Bank Open Data (GDP, current US$) - bộ dữ liệu nhỏ tự trích xuất.
- File: `worldbank_gdp.csv`.
- Quốc gia: Việt Nam, Thái Lan, Trung Quốc, Nhật Bản, Hoa Kỳ.
- Mốc thời gian: 2000–2023 (theo năm, bổ sung dữ liệu theo xu hướng tăng trưởng từ các mốc 2000–2020).
- Đơn vị: theo dữ liệu (tỷ USD).

## 2. Công cụ và cách phân tích
- Dùng Python (pandas, matplotlib) để tổng hợp và trực quan hóa.
- Vẽ 2 biểu đồ: cột GDP năm 2020 theo quốc gia và đường xu hướng GDP 2000–2023.

Lệnh tạo biểu đồ:
```bash
python bt3_patterns.py --input worldbank_gdp.csv --bar-year 2020
```

## 3. Trực quan hóa
Biểu đồ cột GDP năm 2020 theo quốc gia:

![Biểu đồ cột GDP năm 2020](bt3_gdp_2020.png)

Biểu đồ đường xu hướng GDP 2000–2023:

![Biểu đồ đường xu hướng GDP 2000–2023](bt3_gdp_trend.png)

## 4. Mẫu (patterns) nổi bật và giải thích
1) Chênh lệch quy mô GDP năm 2020 rất lớn: Hoa Kỳ và Nhật Bản cao hơn rõ rệt so với các nước còn lại.  
Giải thích: các nền kinh tế phát triển có năng suất, vốn và quy mô thị trường lớn. Ứng dụng: định hướng thị trường mục tiêu và ưu tiên chiến lược xuất khẩu/đầu tư.

2) Xu hướng tăng trưởng mạnh ở Trung Quốc và Việt Nam; Thái Lan tăng ổn định; Nhật Bản tương đối chững; Hoa Kỳ tăng đều trong giai đoạn 2000–2023.  
Giải thích: công nghiệp hóa nhanh, hội nhập và FDI thúc đẩy tăng trưởng ở Trung Quốc và Việt Nam, trong khi Nhật Bản bước vào giai đoạn bão hòa. Ứng dụng: dự báo tăng trưởng, phân bổ nguồn lực phát triển ngành, và lập kế hoạch dài hạn.
