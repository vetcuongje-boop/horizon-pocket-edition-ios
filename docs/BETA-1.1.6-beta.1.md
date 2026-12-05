# Horizon PE: Shared Worlds + Mods 1.1.6-beta.1 · Checklist test

Bản thử nghiệm (beta) của các thay đổi trong PR #24 (Phase 1–4). **Không phải bản chính thức**:
bản chính thức vẫn là 1.1.5.

## 0. Bản beta này là gì

| | |
|---|---|
| Version trong app | `1.1.6` (iOS chỉ cho số trong `MARKETING_VERSION`; chữ "beta.1" nằm ở tên artifact) |
| File | artifact `HorizonPE-1.1.6-beta.1-SharedWorldsMods-unsigned` của workflow **beta-build** (tab Actions), bên trong là `HorizonPE-iOS-unsigned.ipa` |
| Build từ | nhánh `arena/3cc76015-horizon-pocket-edition-ios`, kèm 26 mod native có sẵn (`native-mods/built-in.txt`) |
| Ký | Không ký: cài bằng AltStore, SideStore, Sideloadly hoặc LiveContainer |
| Hạn tải | Artifact được giữ 30 ngày, phải đăng nhập GitHub mới tải được |
| Cập nhật | Không có tag hay release nào: app 1.1.5 không được mời cập nhật lên beta. App beta (1.1.6) cũng không được mời "cập nhật" xuống 1.1.5 |

### Giới hạn đã biết (không cần báo lỗi)

1. **Nút Build (dịch vụ build mod) không dùng được trên beta.** App xin build ở tag
   `v1.1.6-shared-worlds-mods`, tag này chưa có, nên dịch vụ sẽ từ chối. Nếu repo chưa đặt biến
   `HORIZON_MOD_BUILDS_URL` thì trang Mods ghi là bản này không có dịch vụ build. Chỉ cần kiểm tra
   là thông báo dễ hiểu và **app không crash**.
2. File mod mà repo này tự giữ (`packaging/ios/older-bundles/`) được tải từ **nhánh** đã build
   ra beta. Đừng xoá nhánh đó khi còn đang test.
3. 6 mod nhóm B (Chat Animation, Horizon Physics, Mod Menu, Fence Perch, Toggle Sprint,
   Eating Animation) mới được kiểm là **biên dịch được** cho iPhone, chưa ai chạy thử trên máy thật.
4. Phần còn tiếng Anh: Waymap (trình sửa điểm đánh dấu), lời chat của BiomeCompass/TreeFall,
   Enchantment Hints, 175 dòng của Jade.

## 1. Cài đặt & khởi động

- [ ] Cài được bằng công cụ sideload trên **iOS 15.x** (phiên bản thấp nhất được hỗ trợ).
- [ ] Cài được trên một máy **iOS 17/18** trở lên.
- [ ] Lần đầu mở: app vào được màn hình chính, không crash trong lúc chuẩn bị tài nguyên.
- [ ] Thẻ "Có gì mới" của **1.1.6** hiện một lần, có dòng "19 more native mods in the Catalog..."
      và dòng "Native mods' settings respond to a tap...". Nút "New mods" mở được danh sách.
- [ ] Mở lại app: thẻ đó không hiện lại.
- [ ] Cài đè lên 1.1.5 (không xoá app): thế giới, cài đặt, tài khoản vẫn còn nguyên.

## 2. Catalog (Phase 3)

- [ ] Kệ **Mods** có **55** mod "older-format" (36 cũ + 19 mới) cùng các mod khác.
- [ ] Mỗi mod native có nhãn `NATIVE · ...` (`NATIVE · RUST`, `NATIVE · 5 PHÚT` hoặc
      `NATIVE · 30-60 PHÚT`).
- [ ] Game để **Tiếng Việt**: tên, mô tả ngắn và trang của từng mod là tiếng Việt, không có ký tự
      lỗi (ô vuông, `Ã`, `?`).
- [ ] Game để **English**: tất cả là tiếng Anh.
- [ ] **(Phase 4)** Đổi ngôn ngữ **khi app đang chạy**, rồi mở lại Catalog: chữ đổi theo ngay,
      **không phải** khởi động lại app.
- [ ] Mod nào tác giả chưa làm xong có ghi "chưa làm xong" ở trang của nó.
- [ ] Trang của Physics, Horizon Physics và Block Debris có nhắc không dùng chung với nhau.
- [ ] Mở trang và cài thử từng mod mới, ghi kết quả:

  | Mod | Mở trang | Cài (tải về, kiểm tra SHA-256) | Ghi chú |
  |---|---|---|---|
  | biomecompass | [ ] | [ ] | |
  | connected_textures | [ ] | [ ] | |
  | block_debris | [ ] | [ ] | |
  | day_clock | [ ] | [ ] | |
  | death_coords | [ ] | [ ] | |
  | durability_notifier | [ ] | [ ] | |
  | footsteps | [ ] | [ ] | |
  | freecam | [ ] | [ ] | |
  | freelook | [ ] | [ ] | |
  | lively_hands | [ ] | [ ] | |
  | physics | [ ] | [ ] | |
  | sound_physics | [ ] | [ ] | |
  | vein_miner | [ ] | [ ] | |
  | chat_animation | [ ] | [ ] | |
  | horizon_physics | [ ] | [ ] | |
  | mod_menu | [ ] | [ ] | |
  | fence_perch | [ ] | [ ] | |
  | toggle_sprint | [ ] | [ ] | |
  | eatinganimation | [ ] | [ ] | |

- [ ] Tắt mạng rồi cài một mod: báo lỗi rõ ràng, không crash, bật mạng lại thì cài được.

## 3. Cài đặt mod native (Phase 2 + 3)

Vào **Tuỳ chọn > Mods**, với mỗi mod có nút Cài đặt:

- [ ] **Công tắc** (Bật/Tắt): chạm một lần là đổi ngay, chữ cập nhật ngay, không cần thoát ra.
- [ ] **Lựa chọn** (nhiều giá trị): chạm là chuyển sang giá trị kế tiếp.
- [ ] **Thanh trượt**: kéo **ngang** thì đổi giá trị; kéo dọc thì cuộn trang (chạm nhẹ lên thanh
      trượt không đổi giá trị, như vậy là đúng thiết kế).
- [ ] **Nút hành động** (ví dụ "Jade Configuration...", "Reload Plugins"): chỉ hiện tên, không còn
      "Tên: " trống phía sau, và chạm thì có tác dụng.
- [ ] Thoát ra vào lại: giá trị vẫn giữ. Thoát hẳn app mở lại: vẫn giữ.
- [ ] Game để tiếng Việt: nút, mô tả và phím của 14 mod đã dịch là tiếng Việt (AppleSkin,
      Armor Status, BiomeCompass, Connected Textures, Coords HUD, Dynamic Lights, Enchantment Hints,
      Right Harvest, Shulker Peek, SmartF3, Status Effect HUD, TreeFall, Waymap, Zoom, Jade).
- [ ] Mod đã cài nhưng chưa có trong app: bên cạnh có nút **⚠ Chưa biên dịch**. Chạm vào thì mở
      trang giải thích cách Build kèm mô tả mod, bấm Quay lại thì về đúng trang Mods.
- [ ] Bật/tắt một mod trong danh sách: lần chơi sau mod chạy hoặc không chạy theo đúng lựa chọn.

## 4. Mod chạy trong game

Vào một thế giới (Sinh tồn và Sáng tạo), thử các mod có sẵn:

- [ ] Zoom (giữ nút), Waymap (menu và thêm điểm ở đây), Coords HUD, Armor Status, AppleSkin.
- [ ] Jade: nhìn vào khối hoặc sinh vật thì hiện thông tin (tiếng Việt nếu game để tiếng Việt).
- [ ] Dynamic Lights: cầm đuốc thì sáng xung quanh.
- [ ] TreeFall / Vein Miner: chặt cây hoặc đào quặng thì cả cụm rơi ra.
- [ ] Freecam / Freelook: bật tắt được, không kẹt camera.
- [ ] Physics / Block Debris / Sound Physics: chạy mượt trên máy đang test (ghi FPS nếu được).
- [ ] Chơi 20–30 phút liên tục: không crash, không nóng máy bất thường, RAM không tăng mãi (xem
      **Tuỳ chọn > Diagnostics** hoặc Settings > Pin của iOS).

## 5. Nút Build (Phase 1) · chỉ kiểm tra không crash

- [ ] Trang Mods hiện thông báo về dịch vụ build (có, không có, hoặc bị từ chối) dễ hiểu.
- [ ] Chạm Build nếu có: báo lỗi, **không crash**. App không để lại file rác (Phase 4: tải lỗi
      thì xoá cả file zip lẫn `.ipa` dở).
- [ ] Đóng app trong lúc đang chờ build rồi mở lại: không crash, trạng thái hiện đúng.

## 6. Kiểm tra lỗi cũ có tái phát không

- [ ] Chơi một mình: tạo, lưu, mở lại thế giới.
- [ ] Vào server (ví dụ CubeCraft): resource pack của server không làm hỏng nút cảm ứng.
- [ ] Shared Worlds: mở thế giới chung và mời bạn vào được. Voice chat nghe và nói được.
- [ ] Resource pack lớn (ví dụ Patrix) và gói Entity Texture Features: hiện đúng, bật tắt pack không
      làm đóng game.
- [ ] Điều khiển cảm ứng: giữ Tấn công hoặc Dùng, thanh hotbar, trình chỉnh bố cục nút.
- [ ] Tay cầm (nếu có): di chuyển, menu, nút zoom và nút waypoint.
- [ ] Nhạc riêng của bạn vẫn phát trong lúc chơi.
- [ ] Chạy nền rồi quay lại: game tiếp tục, không mất âm thanh.

## 7. Khi gặp lỗi

1. **Tuỳ chọn > Diagnostics > Export diagnostic ZIP** (xuất file chẩn đoán). Báo cáo chỉ nằm trên
   máy; hãy xem lại trước khi gửi.
2. Ghi lại: máy (ví dụ iPhone 12), phiên bản iOS, các mod đang bật, ngôn ngữ của game, và các bước
   để lặp lại lỗi.
3. Mở issue trên GitHub `vetcuongje-boop/horizon-pocket-edition-ios`, kèm file ZIP và ảnh hoặc video
   nếu có.

## Kết quả

| Người test | Máy / iOS | Ngày | Mục đạt | Mục lỗi (số issue) |
|---|---|---|---|---|
| | | | | |
