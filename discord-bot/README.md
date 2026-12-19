# luros • Chế độ mặc định chỉ dùng lệnh `/`
Node 22.13+, `npm ci`, tạo `.env` chỉ chứa `DISCORD_TOKEN=...`, rồi `node --env-file=.env bot.js`. Bật Server Members Intent; không cần Message Content Intent hoặc API AI. Cấp bot quyền xem, gửi tin, đính kèm ảnh, đọc lịch sử, thêm cảm xúc và quản lý kênh. Không cấp Administrator.

Quản trị viên có Quản lý máy chủ + Quản lý kênh dùng `/setup` rồi xác nhận. Tạo danh mục LUROS và ba kênh công khai, tự đặt kênh báo cáo, không xoá kênh cũ. `/menu`, `/trogiup`, `/taoanh`, `/phantich`. Không có CHANNEL_IDS thì lệnh dùng được ở mọi kênh Discord cho phép. Nếu đặt CHANNEL_IDS, chỉ dùng trong các kênh đã chọn và các kênh bot tạo. `/caidat` chuyển báo cáo sang kênh hiện tại. Giữ SQLite để nhớ kênh và mốc.

## Tuỳ chọn cũ: đọc tin nhắn
Chỉ áp dụng hướng dẫn lệnh `!`, chống spam, AI và điểm tin nhắn dưới đây khi đặt `ENABLE_MESSAGES=true`, bật Message Content Intent và chọn CHANNEL_IDS.
Chế độ lệnh không AI: chỉ đặt DISCORD_TOKEN và CHANNEL_IDS trong .env, bỏ cả hai khóa AI. Bật Message Content Intent. Gõ !help. !poll cần Add Reactions. Danh sách việc lưu theo người và kênh tới khi !clearlist; lệnh và phản hồi hiển thị công khai trong kênh.
Tên bot: `luros`

Tiểu sử (Developer Portal → General Information → Description):
```
AI thích tám chuyện, mê Minecraft.
GitHub: https://github.com/vetcuongje-boop
TikTok: @lvc38_
```

Trong Discord Developer Portal tạo Application → Bot, chọn tên/avatar, bật Message Content Intent. Mời bot bằng OAuth2 scope bot với View Channel, Send Messages và Read Message History. Bật Developer Mode để copy ID các kênh được phép.

Tạo `.env` riêng trên máy chạy bot (không gửi token vào chat):
```
DISCORD_TOKEN=
OPENAI_API_KEY=
CHANNEL_IDS=123,456
```
Tuỳ chọn `PERSONA`, `MODEL`, `DB_PATH`. Chạy `npm ci` rồi `node --env-file=.env bot.js`. Muốn online liên tục cần host chạy Node và ổ đĩa bền vững. API tính phí, đặt giới hạn sử dụng trước khi mở nhiều kênh.

Thông báo thành viên trước khi bật: bot gửi văn bản được chọn và lịch sử hội thoại tới OpenAI, kể cả một số câu hỏi không tag. SQLite lưu tối đa 8 cặp hỏi đáp mỗi người mỗi kênh, hết hạn sau 30 ngày không tương tác. Gõ `!forget` để xoá lịch sử cục bộ ở kênh hiện tại, không xoá tin Discord. Bot chỉ đọc văn bản; khi bận sẽ bỏ qua tin mới trong cùng kênh.

## Máy ảo miễn phí có Docker Compose
Trong thư mục discord-bot, tạo `.env` (chmod 600), dùng `GEMINI_API_KEY` thay cho `OPENAI_API_KEY`. Chọn `MODEL` theo danh sách model miễn phí còn hoạt động trong AI Studio. Không bật thanh toán nếu chỉ muốn dùng miễn phí. Với Gemini, nội dung được gửi tới Google thay vì OpenAI; thông báo thành viên và tránh kênh riêng tư. Dịch vụ miễn phí có thể dùng dữ liệu để cải thiện sản phẩm.

Chạy `docker compose up -d --build`, kiểm tra `docker compose logs --tail=30`. Docker cần tự chạy khi máy khởi động. Volume memory giữ SQLite khi thay container; không dùng `down -v`. Không cần mở cổng mạng đến bot. Hạn mức API và việc thu hồi máy ảo miễn phí có thể gây gián đoạn.

## Cập nhật profile luros một lần
Sau khi đặt DISCORD_TOKEN trong .env, chạy `node --env-file=.env profile.js` hoặc `docker compose run --rm --build luros node profile.js`. Ghi đè avatar, banner và mô tả ứng dụng với hai URL công khai, không phải tài khoản liên kết đã xác minh.

## Cộng đồng và thống kê
Bật **Server Members Intent** và **Message Content Intent** trước khi chạy. Mời với bot + applications.commands. Cấp xem, gửi, đọc lịch sử, đính kèm tệp và thêm cảm xúc ở các kênh trong CHANNEL_IDS. Để xoá tin rác cần Quản lý tin nhắn; đuổi/cấm/tạm tắt tiếng cần từng quyền tương ứng và vai trò cao hơn đối tượng. Phiếu hỗ trợ cần Quản lý kênh và quyền thiết lập ghi đè vai trò. Không cần cấp Quản trị viên cho bot.

- Quản lý máy chủ chạy `/caidat` tại kênh nhận báo cáo. Chạy lại ở kênh khác sẽ chuyển kênh. Các nút bật/tắt chào mừng, tự trả lời, lọc tin thứ 6 trở đi trong 5 giây và đổi màu ảnh. `/phantich` xuất ảnh ngay. Bắt đầu từ mốc tròn trăm kế tiếp sau lần cấu hình đầu tiên. Không dựng lại lịch sử trước đó. Khi bot trở lại, các mốc bỏ lỡ dựa trên tổng hiện tại, không phải ảnh chụp lịch sử.
- `/menu` mở nút tương tác, `!trogiup` xem lệnh thường. `!hotro` tạo kênh dành cho người mở, bot và quản trị viên có quyền Administrator. Dùng nút đóng để xoá kênh. `!tangqua 30 Tên quà` chọn ngẫu nhiên một người đã bấm tham gia sau 30 phút, người tổ chức tự trao quà.
- SQLite lưu tổng vào/ra theo ngày, mã người dùng và tiến trình trò chơi theo máy chủ, phiếu đang mở và lượt bốc thăm. Tin nhắn từ 4 ký tự trở lên được cộng 2 điểm tối đa mỗi phút. Chỉ triển khai một tiến trình cho một cơ sở dữ liệu. Không cần API AI cho các tính năng này.
