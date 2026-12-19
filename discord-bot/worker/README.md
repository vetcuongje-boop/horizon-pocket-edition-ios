# luros cho Cloudflare Workers
Bản độc lập, không chạy đồng thời với bot Gateway trên cùng ứng dụng. Chỉ hỗ trợ 10 lệnh trong `/menu`. Không cần Node trên điện thoại.

1. Workers & Pages → Create application → Start with Hello World → đặt tên `luros` → Deploy. Edit code → thay toàn bộ mã bằng nội dung `luros.mjs` (ES module) → Deploy.
2. Tạo D1 SQL database `luros`. Trong Worker → Bindings → Add binding → D1 Database → tên biến `DB`, chọn cơ sở vừa tạo.
3. Settings → Variables and Secrets: Text `APP_ID` = `1583733711361409066`, Text `PUBLIC_KEY` = Public Key trong General Information của Discord, Secret `DISCORD_TOKEN` = bot token (không thêm chữ Bot). Lưu và triển khai. Không dán token vào mã hoặc chat.
4. Discord Developer Portal → ứng dụng luros → General Information → Interactions Endpoint URL → dán URL https://…workers.dev → lưu. Discord gửi PING đã ký, Worker tự tạo bảng và đăng ký lệnh toàn cục. Nếu chưa có lệnh, kiểm tra Logs và lưu lại endpoint sau khi sửa cấu hình. Bot cần quyền xem, gửi, đính kèm tệp, quản lý kênh. Không cần Administrator. Xoá các lệnh riêng máy chủ của bản Node cũ nếu có xung đột tên.
5. Quản trị viên dùng `/setup` để tạo ngay ba kênh công khai và danh mục. Không đổi kênh cũ. Để tự kiểm tra mốc 100, thêm Cron Trigger `*/15 * * * *` trên Worker. Tổng thành viên ước tính, không phải lịch sử vào/ra. Mỗi lần kiểm tra đăng tối đa một mốc tiếp theo mỗi máy chủ. Lệnh chạy qua HTTP, bot có thể hiện ngoại tuyến.

Biên dịch lại sau khi sửa: npm ci trong discord-bot rồi npm ci, npm run build và npm test trong worker. Bản dán đã gồm fflate và phông bitmap tạo từ DejaVu Sans Bold.
