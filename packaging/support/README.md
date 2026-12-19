# Starling Support — triển khai riêng

Đây là dịch vụ riêng, không phải GitHub Issues. Không tự mở cổng công khai khi cài game. Mỗi tài khoản người chơi có một luồng trao đổi riêng với tài khoản quản trị `support`. Không dùng thông tin Microsoft/Minecraft. Không có AI hay chuyển tiếp nội dung ra ngoài. Quản trị viên đọc được toàn bộ tin và tệp; không phải mã hóa đầu cuối.

## Cài trên máy chủ

1. Dùng Node.js 24 LTS, một tiến trình duy nhất, tài khoản hệ thống không đặc quyền. Không đặt thư mục dữ liệu dưới web root, không phục vụ bằng static server. Dùng ổ đĩa riêng có quota và sao lưu mã hóa. Không chia sẻ file `.db`, `-wal`, `-shm` hay phiên đăng nhập.
2. `node test.mjs` trong thư mục này: cần cổng loopback 18139 và khoảng 110 MiB đĩa trống. Bài thử chạy riêng, không dùng dữ liệu thật.
3. Cấu hình thông qua biến môi trường của dịch vụ: `ORIGIN=https://support.example.org` (thay bằng tên miền thật, không dấu `/` cuối), `DATA=/var/lib/starling-support`, `PORT=8080`, `FILE_GIB=20`. Tạo thư mục và cấp quyền ghi riêng cho tài khoản dịch vụ. Lần đầu cấp `INITIAL_PASSWORD` ngẫu nhiên 16–128 ký tự bằng kho bí mật của máy chủ. Không ghi vào mã nguồn, IPA, lịch sử shell hay log. Chạy `node server.mjs`. Khi đã tạo tài khoản quản trị, bỏ biến mật khẩu và khởi động lại, dùng trình quản lý tiến trình tự khởi động lại khi lỗi. Không có cơ chế khôi phục mật khẩu bằng email.
4. Đặt reverse proxy HTTPS trên **cùng máy**, ghi đè X-Real-IP, không log tên tệp trong query string. Không công khai cổng Node. Ví dụ Caddy (thay tên miền):

```caddy
support.example.org {
    request_body {
        max_size 140MB
    }
    reverse_proxy 127.0.0.1:8080 {
        header_up X-Real-IP {remote_host}
    }
}
```

Đảm bảo mọi proxy/CDN chấp nhận PUT/POST lớn hơn 134217728 byte, thời gian gửi tối đa 15 phút. Proxy giới hạn 100 MB sẽ chặn trước khi ứng dụng nhận. Test lại từ iPhone qua tên miền thật. Giới hạn lưu tệp 512 MiB/tài khoản người chơi, 128 MiB/tệp; giới hạn tổng chỉ áp dụng cho tệp, cần giám sát cả DB, tải và băng thông. Đặt giới hạn đăng ký, lưu lượng và chống spam tại proxy trước phát hành rộng. Không tự mở file đính kèm; mọi file là dữ liệu không tin cậy, chưa quét virus. Tin và tệp quá 30 ngày dọn theo giờ; tài khoản giữ đến khi quản trị xóa. Đặt chính sách sao lưu/xóa tương ứng và công bố thông tin liên hệ về dữ liệu cá nhân.

## Launcher và quản trị

Đặt biến công khai `STARLING_SUPPORT_URL` bằng chính `ORIGIN` ở bước Cargo biên dịch ứng dụng iOS. Đây chỉ là URL, không bao giờ chứa khóa. Cài đặt → Chẩn đoán → Hỗ trợ mở SafariServices trong app. Nếu chưa cấu hình, Export ZIP vẫn hoạt động độc lập. Không tự gửi log, ảnh hay thông tin máy. Người chơi xuất ZIP vào Files, xem lại và tự đính kèm. Chat kiểm tra tin mới khoảng 3,5 giây một lần khi trang đang hiển thị. Không có thông báo đẩy hay tải tiếp khi thoát. Hộp thư hiển thị tối đa 200 tin gần nhất sau khi đồng bộ.

Đăng nhập trên tên miền đó bằng `support` từ trình duyệt riêng để xem danh sách người chơi, chọn luồng, tải tệp và trả lời. Tránh dùng tài khoản quản trị trên thiết bị chung. Các bản IPA cũ không có nút hỗ trợ vẫn dùng được cùng URL trong Safari. Trước khi phát hành, kiểm tra TLS, lưu phiên, quyền phòng, gửi ảnh, tải ZIP >100 MB, gián đoạn mạng, dung lượng và phục hồi sao lưu trên môi trường thật. Bài thử cục bộ không thay thế kiểm tra iOS hay thử tải nhiều người.
