# Thử Ribbon EqnTide trên bản fork đã cài WPS

Gói này chỉ có JavaScript và tài nguyên Ribbon. Dùng với bản fork đã hiện tab EqnTide. Không cần cài lại ứng dụng hay thay đổi cấu hình bảo mật.

1. Thoát hẳn WPS bằng Command+Q. Trong Finder, chọn Go → Go to Folder rồi tìm thư mục đã có EqnTide trong một trong hai vị trí sau.

   - `~/Library/Containers/com.kingsoft.wpsoffice.mac/Data/Library/Application Support/Kingsoft/wps/jsaddons`
   - `~/Library/Application Support/Kingsoft/wps/jsaddons`

2. Thử Writer trước. Đổi tên mục `EqnTide_1.0.0` thành `EqnTide_1.0.0.backup` trong cùng thư mục, kể cả khi đó là liên kết. Nếu đã có bản backup, dừng lại. Giữ nguyên `EqnTide`, `publish.xml` và `authaddin.json`. Nếu không thấy mục phiên bản này, đừng tạo mới.
3. Chép thư mục `wps-probe` vào jsaddons và đổi tên bản sao thành `EqnTide_1.0.0`. Mở Writer và bấm **EqnTide Test → Test click**. Nếu hiện hộp thoại, WPS đã gọi được JavaScript độc lập với Bridge. Nếu vẫn mờ, ghi lại phiên bản WPS và nguồn tải.
4. Thoát WPS. Di chuyển bản sao thử ra ngoài jsaddons. Chép thư mục `wps-docs` vào và đổi tên bản sao thành `EqnTide_1.0.0`. Kiểm tra bốn nút, đặc biệt biểu tượng DOCX của Batch Converter. Nếu nút đã bấm được nhưng Bridge báo lỗi xác thực, ghi nhận riêng. Gói thử không chứa token.
5. Thoát WPS, di chuyển bản sao thử ra ngoài và đổi tên bản backup về đúng tên ban đầu. Chỉ xóa các bản sao thử. Để thử Presentation, lặp lại với `EqnTideSlides_1.0.0` và `wps-slides`.

Chỉ gửi kết quả bấm nút, trạng thái icon, phiên bản WPS/macOS và ảnh đã che dữ liệu riêng. Không gửi tệp token hay toàn bộ thư mục profile.
