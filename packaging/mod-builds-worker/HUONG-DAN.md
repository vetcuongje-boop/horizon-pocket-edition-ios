# Bật nút Build trong game (dịch vụ build mod)

Nút **Build** ở **Options > Mods** chỉ có trong app được build kèm địa chỉ của một dịch vụ build
mod. Nếu không có địa chỉ đó, trang Mods ghi *"This copy of the app has no build service"* và không
có nút Build. Cả bản 1.1.6 beta có mods lẫn bản không mods đều cần dịch vụ này.

iPhone không chạy được code mà app không mang sẵn, nên native mod phải được biên dịch thẳng vào app.
Khi bạn bấm Build, game gửi yêu cầu tới một dịch vụ nhỏ trên Cloudflare (miễn phí). Dịch vụ đó chạy
workflow `mod-build` của repo này trên GitHub, rồi game tải file `.ipa` đã có mod về để bạn cài đè
lên app cũ. Thế giới, cài đặt và tài khoản vẫn giữ nguyên.

Bạn làm một lần, khoảng 10 phút, làm được ngay trên trình duyệt điện thoại. Chỉ bạn làm được, vì
cần tài khoản GitHub và Cloudflare của chính bạn.

## Bước 1. Tạo token GitHub

1. Mở <https://github.com/settings/personal-access-tokens/new>.
2. **Repository access**: chọn *Only select repositories*, chọn `horizon-pocket-edition-ios`.
3. **Permissions > Repository permissions > Actions**: chọn *Read and write*. Các mục khác để nguyên.
4. Bấm **Generate token** và sao chép token (chỉ hiện một lần). Đừng gửi token này cho ai.

## Bước 2. Đưa dịch vụ lên Cloudflare

1. Bấm nút này (đăng nhập hoặc tạo tài khoản Cloudflare miễn phí):

   [![Deploy to Cloudflare](https://deploy.workers.cloudflare.com/button)](https://deploy.workers.cloudflare.com/?url=https://github.com/vetcuongje-boop/horizon-pocket-edition-ios/tree/main/packaging/mod-builds-worker)

2. Cho phép Cloudflare kết nối tài khoản GitHub.
3. Ở ô **GITHUB_TOKEN**, dán token ở bước 1.
4. Bấm **Deploy**. Xong sẽ hiện địa chỉ dạng `https://horizon-pe-mod-builds.ten-ban.workers.dev`.
   Sao chép lại.
5. **Quan trọng:** `REPO` phải là repo của bạn, và phải sửa **trong file `wrangler.toml`** ở nhánh
   `main` (sửa trên trang Cloudflare sẽ bị ghi đè ở lần deploy sau). Mở
   <https://github.com/vetcuongje-boop/horizon-pocket-edition-ios/edit/main/packaging/mod-builds-worker/wrangler.toml>,
   đổi dòng `REPO = "shopifygav222/horizon-pocket-edition-ios"` thành
   `REPO = "vetcuongje-boop/horizon-pocket-edition-ios"` rồi bấm **Commit changes**. Nếu Worker trên
   Cloudflare có tên khác `horizon-pe-mod-builds` (ví dụ `horizon-pocket-edition-ios`), sửa luôn
   dòng `name = ...` cho trùng tên đó, nếu không bản build trên Cloudflare sẽ báo lỗi tên.
6. Nếu Worker được tạo bằng **Import a repository** (không qua nút Deploy): vào Worker >
   **Settings > Build**, đặt **Root directory** là `packaging/mod-builds-worker`; và vào
   **Settings > Variables and Secrets > Add**, loại **Secret**, tên `GITHUB_TOKEN`, giá trị là token.

Kiểm tra: mở địa chỉ đó trên trình duyệt, phải thấy `{"service":"horizon-pe-mod-builds","api":1}`.

## Bước 3. Gửi địa chỉ đó cho trợ lý (hoặc đặt biến trong repo)

Có một trong hai cách:

- Gửi địa chỉ ở bước 2 (không phải token) cho trợ lý: nó sẽ ghi vào
  `crates/horizon-client/src/mod_builds.rs` (`FORK_SERVICE`).
- Hoặc tự đặt biến: trên GitHub, **Settings > Secrets and variables > Actions > Variables >
  New repository variable**. Tên `HORIZON_MOD_BUILDS_URL`, giá trị là địa chỉ ở bước 2,
  **không** có dấu `/` ở cuối.

## Bước 4. Build lại hai bản 1.1.6 beta

App đã cài từ trước không tự có nút Build, nên phải cài bản build **sau** bước 3.

| Bản | Tag | Edition trong app | Khi bấm Build |
| --- | --- | --- | --- |
| Có mods | `v1.1.6-shared-worlds-mods` | Shared Worlds + Mods | build 1.1.6 + mod có sẵn + mod bạn chọn |
| Không mods | `v1.1.6-shared-worlds` | Shared Worlds | build 1.1.6 nguyên bản + đúng mod bạn chọn |

`ios.yml` chọn edition theo tên tag (`HORIZON_IOS_EDITION`), và `mod-build.yml` không thêm mod có
sẵn khi build ở tag `-shared-worlds`. Cả hai file `.ipa` nằm trong release
`v1.1.6-shared-worlds-mods` (pre-release).

## Lưu ý

- Dịch vụ build ở **tag của bản đang cài**. Đừng xoá hai tag trên: máy đang cài bản đó sẽ báo
  *"This app's version has no builds with mods"*.
- Mỗi lần build biên dịch cả game: khoảng 30 đến 60 phút. Build lại đúng bộ mod đã build trước
  (trong 90 ngày) thì có ngay.
- Chỉ build được mod có trong `packaging/ios/catalog-buildable.json` (hoặc mod định dạng cũ trong
  `older-mods.json`, đúng phiên bản). Mod khác hiện *"... can't be built into the app"*.
- Giới hạn: 6 lần build mới mỗi ngày cho một máy, 24 mod mỗi lần build (`wrangler.toml`).

## Khi game báo lỗi

| Game ghi | Cách xử lý |
|---|---|
| "This copy of the app has no build service" | Bản đang cài được build trước bước 3: cài bản build lại ở bước 4 |
| "The build service is not set up" | Bước 2 chưa xong, hoặc ô token để trống |
| "GitHub did not start the build (401)" hoặc "(403)" | Token hết hạn hoặc thiếu quyền *Actions: Read and write*: tạo token mới, dán vào Worker trên Cloudflare (**Variables and Secrets**) |
| "This app's version has no builds with mods" | Tag của bản đang cài không có, hoặc `REPO` của Worker chưa sửa (bước 2.5) |
| "The build failed at: ..." | Xem run **mod-build** trong tab **Actions** của repo |
