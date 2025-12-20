# BTH2 - BT4: Ứng dụng LLMs hỗ trợ khai thác thông tin

## 1. Bài báo được chọn
- Tên bài báo: BERT: Pre-training of Deep Bidirectional Transformers for Language Understanding.
- Tác giả: Jacob Devlin, Ming-Wei Chang, Kenton Lee, Kristina Toutanova (2018).
- Nguồn: Google Scholar (arXiv:1810.04805).

## 2. Công cụ sử dụng
- ChatGPT dùng để hỗ trợ tóm tắt và trích xuất thông tin chính.

## 3. Hình minh họa
![Sơ đồ tiền huấn luyện BERT](images/bt4_bert_pretrain.png)

## 4. a) Tóm tắt 200 từ
Bài báo “BERT: Pre-training of Deep Bidirectional Transformers for Language Understanding” giới thiệu mô hình BERT dựa trên Transformer encoder, học biểu diễn ngôn ngữ theo hai chiều bằng tiền huấn luyện trên văn bản (Wikipedia và BookCorpus). Tác giả đề xuất hai nhiệm vụ tiền huấn luyện: Masked Language Model (ẩn một số token và dự đoán lại) và Next Sentence Prediction (dự đoán quan hệ giữa hai câu). Sau khi tiền huấn luyện, BERT được fine-tune cho các tác vụ NLP như phân loại câu, gán nhãn chuỗi và hỏi đáp mà chỉ cần thêm một lớp phía trên. Kết quả trên GLUE, SQuAD và các tập dữ liệu cho thấy BERT vượt trội so với các mô hình trước đó nhờ ngữ cảnh hai chiều và khả năng chuyển giao. Em thấy điểm hay là một mô hình chung có thể dùng cho nhiều bài toán chỉ bằng fine-tune, giảm công sức thiết kế đặc thù. Tuy nhiên, mô hình khá nặng, cần tài nguyên lớn, giới hạn độ dài chuỗi 512 token và huấn luyện tốn thời gian. Bài báo đã mở ra hướng pre-training rồi fine-tune, ảnh hưởng rõ đến các nghiên cứu NLP sau.

## 5. b) Trích xuất thông tin chính
- Vấn đề nghiên cứu: Cần mô hình biểu diễn ngôn ngữ hai chiều, có khả năng chuyển giao mạnh, giảm phụ thuộc vào thiết kế đặc thù từng tác vụ.
- Phương pháp: Tiền huấn luyện Transformer encoder với hai nhiệm vụ MLM và NSP trên corpora lớn, sau đó fine-tune với kiến trúc tối thiểu cho từng tác vụ.
- Kết quả: Vượt chuẩn SOTA tại thời điểm công bố trên GLUE và SQuAD; hiệu quả nổi bật ở các bài toán hiểu ngữ cảnh dài và suy luận.
- Hạn chế: Chi phí tính toán cao, giới hạn độ dài chuỗi 512 token; NSP về sau bị đặt câu hỏi về hiệu quả; khó áp dụng trực tiếp cho tài nguyên phần cứng thấp.

## 6. AI Tóm tắt tự viết
BERT đề xuất tiền huấn luyện hai chiều dựa trên Transformer encoder nhằm học biểu diễn ngữ nghĩa giàu ngữ cảnh. Khác với các mô hình một chiều trước đó, BERT sử dụng nhiệm vụ che từ (MLM) để khai thác ngữ cảnh hai phía và nhiệm vụ dự đoán câu kế tiếp (NSP) để nắm quan hệ liên câu. Mô hình được huấn luyện trên dữ liệu quy mô lớn và sau đó tinh chỉnh cho từng tác vụ bằng một tầng phân loại đơn giản. Kết quả thực nghiệm chứng minh BERT đạt thành tích vượt trội trên các benchmark chuẩn, mở rộng khả năng chuyển giao kiến thức ngôn ngữ. Tuy vậy, chi phí huấn luyện và triển khai cao cùng giới hạn chiều dài chuỗi là những rào cản thực tế, đồng thời NSP chưa phải thành phần tối ưu cho mọi bài toán.

## 7. So sánh tóm tắt AI và tóm tắt tự viết
- Điểm mạnh AI: Bao quát nội dung nhanh, cấu trúc rõ ràng, nêu đủ bối cảnh và tác động tổng quát của bài báo.
- Điểm hạn chế AI: Ít nhấn mạnh mức độ mới về kỹ thuật và các tranh luận hậu kiểm (ví dụ hiệu quả NSP), chi tiết kỹ thuật còn khái quát.
- Tóm tắt tự viết: Tập trung hơn vào đóng góp cốt lõi và hạn chế phương pháp, làm rõ hàm ý triển khai và đánh giá phản biện.
