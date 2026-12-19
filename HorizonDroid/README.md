# HorizonDroid 0.1 — thử nghiệm trên RootHide

Đây là công cụ đóng gói cá nhân, không phải Android mới hoặc bản port Rust.
Engine: [LiquidAPK 0.74.131](https://github.com/heyobi/apk-on-iphone/releases/tag/v0.74.131),
[nguồn chính xác, GPL-3.0-or-later và NOTICE](https://github.com/heyobi/apk-on-iphone/tree/9889c083c87c9e32f0cca98230e21a647333f5d3).
Không phát hành lại DEB; giữ thông báo bản quyền và tài nguyên Android của tác giả.

Trong thư mục riêng ở Luros, chạy `python3 -I build.py`. Thêm `--ipa-only` để chỉ tải và xác minh.
Có thể tự đặt `ApkOnIphone.ipa` đúng bản cạnh script. Nếu SHA sai, kiểm tra và bỏ tệp lỗi
(.ipa.part hoặc .ipa) trước khi thử lại. Không có script tự cài, không sửa hệ thống.
DEB đổi bundle ID, tên hiển thị, chuyển link Android tuyệt đối thành tương đối và ký ad hoc;
không cấp entitlement đặc quyền. Chưa kiểm chứng đường dẫn dữ liệu, sandbox, hạn mức bộ nhớ,
khả năng ký/chạy trên Dopamine RootHide. Nếu lỗi thì gỡ DEB trong Sileo và thử IPA gốc.

Ưu tiên thử bản IPA trong môi trường sideload có sandbox. Không coi APK như đã được cách ly,
nhất là với jailbreak. Không dùng APK lạ, không đăng nhập tài khoản thật.
Kiểm tra trong Developer: address-space probe → ART hello-world → thử Add APK với một app
nhỏ, không phụ thuộc Google Play. Lần đầu giữ app ở foreground. Nếu lỗi lưu log, không gửi
thông tin cá nhân. Không phải Windows, không có Google Play hay JRE desktop cho file JAR.

## Zalith 2.9.3: crash lúc onCreate

`early-activity.patch` áp dụng cho source LiquidAPK `9889c083c87c9e32f0cca98230e21a647333f5d3` bằng `git apply`. Đăng ký app/thread trước bindApplication thay vì đợi finishAttachApplication. Cần build lại `aoi.dex` theo workflow upstream trước khi đóng gói; `build.py` vẫn dùng IPA gốc, không tự áp dụng patch. Đây là lỗi phụ khi hiển thị lỗi khởi động: kiểm tra `Documents/apps/com.movtery.zalithlauncher.v2/media/0/Android/data/com.movtery.zalithlauncher.v2/files/logs/launcher_crash.log` trước khi cài lại. Chưa xác minh trên thiết bị.

### DroidVault (Luros, thủ công)

Sau khi biên dịch thành công, đóng LiquidAPK. Trong Filza sao chép riêng `Documents/apps/<package>/app/apk` sang `Projects/HorizonDroid/apk` của Luros, không lấy dữ liệu tài khoản. Chạy `python3 -I cache.py save apk`. Vault giữ nhiều bản và không sao lưu APK gốc. Giữ APK gốc riêng. Xem `python3 -I cache.py list`.

Sau khi cài lại cùng bản LiquidAPK và cùng APK, hủy tác vụ biên dịch mới, đóng app. Chép thư mục `apk` mới sang Luros (không trộn với bản cũ); đổi tên `oat` nếu có. Chạy `python3 -I cache.py restore apk`. Chép `oat` vừa tạo về cạnh `base.apk` trong Filza (đổi tên oat cũ, giữ quyền ghi cho mobile). Android có thể yêu cầu biên dịch lại. Không nhập cache của người khác. Chế độ chỉ chép `apk` kiểm tra SHA256 của APK, không kiểm tra phiên bản Android; chỉ dùng cùng runtime. Nếu Luros truy cập được đường dẫn thư mục package, có thể truyền đường dẫn đó thay cho `apk` ở cả hai lệnh để kiểm tra thêm hash aoi.dex. Không xóa Luros hoặc thư mục vault trước khi sao lưu ra ngoài.
