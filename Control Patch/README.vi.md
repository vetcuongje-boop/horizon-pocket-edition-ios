# Control Patch

`default.json` là profile GoyControl mặc định được gửi kèm cho Horizon PE. Khi chưa có `horizon-touch.json`, profile này làm bố cục khởi đầu; nếu profile bảo vệ `controls/goycontrol/default.json` chưa tồn tại, nó cũng được dùng để tạo profile Default. Cấu hình đang dùng và profile đã tạo sẽ không bị ghi đè.

Chỉ `default.json` được nhập tự động. Các file JSON khác trong thư mục này không được thêm vào danh sách profile. Vì vậy `farzx-control-amethyst-v1-5m.json` được giữ lại ngoài ứng dụng theo yêu cầu.

Profile dùng cùng cấu trúc JSON điều khiển Horizon PE. Hai file bạn vừa gửi đều có cấu trúc này; có thể thay file `default.json` để cập nhật bố cục mặc định trước khi cài lại ứng dụng.
