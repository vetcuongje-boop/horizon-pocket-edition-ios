# Bật nút Build trong game (dịch vụ build mod)

Nút **Build** ở **Options > Mods** chỉ hiện trong app được build **sau khi** repo có biến
`HORIZON_MOD_BUILDS_URL`. Nếu thiếu biến này, trang Mods ghi *"This copy of the app has no build
service"* và không có nút Build.

iPhone không chạy được code mà app không mang sẵn, nên native mod phải được biên dịch thẳng vào app.
Khi bạn bấm Build, game gửi yêu cầu tới một dịch vụ nhỏ trên Cloudflare (miễn phí). Dịch vụ đó chạy
workflow `mod-build` của repo này trên GitHub, rồi game tải file `.ipa` đã có mod về để bạn cài đè
lên app cũ. Thế giới, cài đặt và tài khoản vẫn giữ nguyên.

Làm một lần, khoảng 10 phút, làm được ngay trên trình duyệt điện thoại.

> Cần merge thay đổi này vào `main` trước: nút Deploy lấy mã ở nhánh `main` của fork, và
> `wrangler.toml` ở đó phải ghi `REPO = "vetcuongje-boop/horizon-pocket-edition-ios"`.

## Bước 1. Tạo token GitHub

1. Mở <https://github.com/settings/personal-access-tokens/new>.
2. **Repository access**: chọn *Only select repositories*, chọn `horizon-pocket-edition-ios`.
3. **Permissions > Repository permissions > Actions**: chọn *Read and write*. Các mục khác để nguyên.
4. Bấm **Generate token** và sao chép token (chỉ hiện một lần).

## Bước 2. Đưa dịch vụ lên Cloudflare

1. Bấm nút này (đăng nhập hoặc tạo tài khoản Cloudflare miễn phí):

   [![Deploy to Cloudflare](https://deploy.workers.cloudflare.com/button)](https://deploy.workers.cloudflare.com/?url=https://github.com/vetcuongje-boop/horizon-pocket-edition-ios/tree/main/packaging/mod-builds-worker)

2. Cho phép Cloudflare kết nối tài khoản GitHub.
3. Ở ô **GITHUB_TOKEN**, dán token ở bước 1. Các ô khác để nguyên.
4. Bấm **Deploy**. Xong sẽ hiện địa chỉ dạng `https://horizon-pe-mod-builds.ten-ban.workers.dev`.
   Sao chép lại.

Kiểm tra: mở địa chỉ đó trên trình duyệt, phải thấy `{"service":"horizon-pe-mod-builds","api":1}`.

## Bước 3. Báo cho app biết địa chỉ dịch vụ

1. Trên GitHub, vào repo: **Settings > Secrets and variables > Actions > Variables**.
2. **New repository variable**. Tên: `HORIZON_MOD_BUILDS_URL`. Giá trị: địa chỉ ở bước 2,
   **không** có dấu `/` ở cuối.

## Bước 4. Build lại app để có nút Build

App đã cài từ trước không tự có nút Build: phải cài một bản build **sau** bước 3.

1. **Actions > ios > Run workflow**, nhánh `main`, tích **Make and keep the unsigned .ipa**, và
   dán vào ô **Native mods to build in** dòng mod trong `native-mods/built-in.txt` (dòng không bắt
   đầu bằng `#`), rồi chạy.
2. Khi job `ipa` xong (màu xanh), chạy **Actions > fork-release > Run workflow** với số run của
   bước trên. Bỏ trống ô tag: nó dùng version trong `project.yml` (1.1.5) và cập nhật release
   `v1.1.5-shared-worlds-mods`.
3. Cài file `.ipa` mới đè lên app cũ.

## Lưu ý

- Dịch vụ build ở **tag của bản đang cài** (`v1.1.5-shared-worlds-mods`). Đừng xoá tag của bản đã
  phát hành: máy đang cài bản đó sẽ báo *"This app's version has no builds with mods"*.
- Bản 1.1.5 của fork chưa có trong `packaging/ios/mod-builder.json`, nên mỗi lần build biên dịch cả
  game: khoảng 25 đến 45 phút.
- Chỉ build được mod có trong `packaging/ios/catalog-buildable.json` (hoặc mod định dạng cũ trong
  `older-mods.json`, đúng phiên bản). Mod khác hiện *"... can't be built into the app"*.
- Giới hạn: 6 lần build mới mỗi ngày cho một máy, 24 mod mỗi lần build (`wrangler.toml`).

## Khi game báo lỗi

| Game ghi | Cách xử lý |
|---|---|
| "This copy of the app has no build service" | Chưa có biến ở bước 3 lúc build app: làm bước 3 rồi bước 4 |
| "The build service is not set up" | Bước 2 chưa xong, hoặc ô token để trống |
| "GitHub did not start the build (401)" hoặc "(403)" | Token hết hạn hoặc thiếu quyền *Actions: Read and write*: tạo token mới, dán vào Worker trên Cloudflare (**Variables and Secrets**) |
| "This app's version has no builds with mods" | Tag của bản đang cài đã bị xoá: cài bản 1.1.5 |
| "The build failed at: ..." | Xem run **mod-build** trong tab **Actions** của repo |
