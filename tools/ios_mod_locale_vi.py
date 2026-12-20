#!/usr/bin/env python3
"""Add the Vietnamese in-game strings for the three native-source iOS ports.

The source packages remain the checked, pinned upstream packages in mods/horizon. This script
updates their language assets and the package digests in catalog.json deterministically; it does
not compile or run mod code.
"""
import hashlib
import json
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CATALOG = ROOT / 'mods/horizon/catalog.json'

# Translation is keyed to the upstream English string so additions upstream fail closed instead
# of silently leaving an English setting in the Vietnamese build.
BODYMOTION = {
    'Maps In The World': 'Bản đồ trong thế giới',
    "Shows a held map on the player's hands in third person": 'Hiện bản đồ đang cầm trên tay nhân vật ở góc nhìn thứ ba',
    'Climbing Animation': 'Hoạt ảnh leo trèo',
    'Moves the arms and legs while climbing ladders': 'Cử động tay và chân khi leo thang',
    'Face The Ladder': 'Quay mặt về thang',
    'Turns the body toward the ladder while climbing': 'Xoay cơ thể về phía thang khi đang leo',
    'Crawling': 'Bò trườn',
    'Leans the body down while crawling through gaps': 'Cúi thấp người khi bò qua khe hẹp',
    'Eating And Drinking': 'Ăn và uống',
    'Brings held food and drinks up to the mouth': 'Đưa thức ăn và đồ uống trên tay lên miệng',
    'Rowing Boats': 'Chèo thuyền',
    'Moves the arms while rowing a boat': 'Cử động tay khi chèo thuyền',
    'Horse Riding': 'Cưỡi ngựa',
    'Holds the reins while riding a horse': 'Cầm dây cương khi cưỡi ngựa',
    'Item Swap Motion': 'Chuyển động đổi vật phẩm',
    'Plays a small motion when the held item changes': 'Tạo một chuyển động nhỏ khi đổi vật phẩm đang cầm',
    'Petting Animals': 'Vuốt ve động vật',
    'Strokes a wolf or cat you crouch down next to': 'Vuốt ve chó sói hoặc mèo khi bạn ngồi cạnh chúng',
    'Freezing': 'Rét cóng',
    'Shivers and hugs the arms while freezing': 'Run rẩy và khoanh tay khi bị lạnh cóng',
    'Crossbow Aim Limit': 'Giới hạn xoay khi ngắm nỏ',
    'Limits how far the body turns while aiming a crossbow': 'Giới hạn góc xoay cơ thể khi ngắm nỏ',
    'Burning': 'Bốc cháy',
    'Waves the arms while on fire': 'Vung tay khi đang cháy',
    'Animation Smoothing': 'Làm mượt hoạt ảnh',
    'Softens arm and leg movements so they look less snappy': 'Làm dịu chuyển động tay chân để chúng bớt giật cục',
    'No Leg Smoothing': 'Không làm mượt chân',
    'Leaves the legs out of animation smoothing': 'Không áp dụng làm mượt cho chuyển động chân',
    'First Person Only': 'Chỉ ở góc nhìn thứ nhất',
    'Applies the rotation lock only in first person': 'Chỉ khóa hướng xoay cơ thể ở góc nhìn thứ nhất',
    'Lock Every Player': 'Khóa xoay cơ thể mọi người chơi',
    'Applies the rotation lock to all players, not just you': 'Áp dụng khóa xoay cho mọi người chơi, không chỉ riêng bạn',
    'Lock Body Rotation': 'Khóa hướng xoay cơ thể',
    'Keeps the body turned toward where the head looks': 'Giữ cơ thể hướng theo hướng đầu đang nhìn',
    'Swinging Lanterns': 'Đèn lồng đung đưa',
    'Lets held lanterns swing in the hand': 'Cho đèn lồng đang cầm đung đưa theo tay',
    'Hold Up Only Your Items': 'Chỉ giơ vật phẩm của bạn',
    'Only your own held items are raised up to show off': 'Chỉ giơ vật phẩm bạn đang cầm lên để khoe',
    'Elytra Tweaks': 'Tinh chỉnh cánh elytra',
    'Makes the gliding pose with an elytra look more natural': 'Làm tư thế lượn bằng elytra trông tự nhiên hơn',
    'No Items In Bed': 'Cất vật phẩm khi ngủ',
    'Puts held items away while sleeping': 'Cất vật phẩm đang cầm khi ngủ',
    'Still Arms In Bed': 'Giữ tay yên khi ngủ',
    'Keeps the arms resting while sleeping': 'Giữ hai tay ở tư thế nghỉ khi ngủ',
    'Hide Offhand While Drawing A Bow': 'Ẩn tay phụ khi kéo cung',
    'Hides the second-hand item while you draw a bow': 'Ẩn vật phẩm ở tay phụ khi bạn kéo cung',
    'Naruto Running': 'Chạy kiểu Naruto',
    'Trails the arms behind while sprinting, ninja style': 'Duỗi tay ra sau khi chạy nước rút theo kiểu ninja',
    'Hugging': 'Ôm người chơi',
    'Embraces another player you sneak up to': 'Ôm người chơi khác khi bạn lén đến gần họ',
    'Falling': 'Rơi',
    'Raises the arms while falling from high up': 'Giơ tay lên khi rơi từ trên cao',
    'Horse Leg Poses': 'Tư thế chân khi cưỡi ngựa',
    'Poses the legs while riding a horse': 'Điều chỉnh tư thế chân khi cưỡi ngựa',
    'Climb Arm Swing': 'Biên độ vung tay khi leo',
    'How far the arms swing while climbing': 'Tay vung xa đến mức nào khi leo',
    'Climb Arm Reach': 'Tầm với tay khi leo',
    'How high the arms reach while climbing': 'Tay với cao đến mức nào khi leo',
    'Climb Arm Speed': 'Tốc độ leo bằng tay',
    'How fast the arms climb': 'Tốc độ cử động tay khi leo',
    'Smoothing Strength': 'Mức độ làm mượt',
    'How strongly the animations are smoothed': 'Mức độ làm mượt các hoạt ảnh',
    'Normal Angle': 'Góc xoay bình thường',
    'The angle the body keeps to the head in normal play': 'Góc cơ thể giữ theo hướng đầu khi chơi bình thường',
    'Blocking Angle': 'Góc đỡ đòn',
    'The angle the body keeps while blocking with a shield': 'Góc cơ thể giữ khi dùng khiên đỡ đòn',
    'Hold Up Item Offset': 'Độ lệch vật phẩm giơ lên',
    'Moves the held-up item up or down': 'Di chuyển vật phẩm được giơ lên cao hoặc thấp',
    'Hold Up Camera Offset': 'Độ lệch vật phẩm so với camera',
    'Moves the held-up item toward or away from the camera': 'Di chuyển vật phẩm được giơ gần hoặc xa camera',
    'Body Rotation': 'Hướng xoay cơ thể',
    'How the body is locked to the head': 'Cách khóa hướng cơ thể theo đầu',
    'Off': 'Tắt', 'Fixed': 'Cố định', 'Smooth': 'Mượt',
    'Hold Up Mode': 'Chế độ giơ vật phẩm',
    'Which held items are raised up to show off': 'Chọn vật phẩm nào được giơ lên để khoe',
    'Only Chosen': 'Chỉ vật phẩm đã chọn', 'Everything': 'Tất cả', 'Nothing': 'Không vật phẩm nào',
    'Everything But Chosen': 'Tất cả trừ vật phẩm đã chọn',
    'Hold Up Target': 'Hướng giơ vật phẩm',
    'Where a held-up item points': 'Hướng mà vật phẩm được giơ lên sẽ chỉ tới',
    'None': 'Không', 'Camera': 'Camera',
    'Animations': 'Hoạt ảnh', 'Smoothing': 'Làm mượt', 'Rotation': 'Xoay',
    'Body Angles': 'Góc cơ thể', 'Hold Up Items': 'Giơ vật phẩm', 'Fixes': 'Sửa lỗi', 'Fun': 'Thú vị',
    'Settings': 'Cài đặt', 'Lanterns': 'Đèn lồng',
}

SPATIAL_GUI = {
    'Spatial GUI': 'Giao diện không gian', 'Toggle Spatial GUI': 'Bật/tắt giao diện không gian',
    'Enable Spatial GUI': 'Bật giao diện không gian',
    'Master switch to render inventory, creative, and container screens as a 3D plane in the world (off by default; check server rules before enabling on multiplayer servers).': 'Công tắc chính để hiển thị túi đồ, sáng tạo và rương dưới dạng mặt phẳng 3D trong thế giới (mặc định tắt; hãy kiểm tra quy định máy chủ trước khi bật trong chế độ nhiều người chơi).',
    'Camera View Mode': 'Chế độ góc nhìn camera',
    'Third Person swings the camera over your shoulder beside your player model. First Person keeps your normal view.': 'Góc nhìn thứ ba đưa camera ra sau vai, cạnh nhân vật. Góc nhìn thứ nhất giữ nguyên góc nhìn thông thường.',
    'Third Person': 'Góc nhìn thứ ba', 'First Person': 'Góc nhìn thứ nhất',
    'Mirror Third Person Side': 'Đảo bên ở góc nhìn thứ ba',
    'Flips the third-person camera and floating GUI to the opposite side of your player.': 'Đổi camera góc nhìn thứ ba và giao diện nổi sang phía đối diện của nhân vật.',
    'Clear World Backdrop & Blur': 'Bỏ nền tối và làm mờ thế giới',
    'Removes the dark screen tint and background blur so the 3D world behind the GUI stays sharp.': 'Bỏ lớp tối và làm mờ nền để thế giới 3D phía sau giao diện vẫn rõ nét.',
    '3D Drop Shadow': 'Bóng đổ 3D',
    'Draws a subtle floating shadow behind the 3D GUI panel.': 'Vẽ bóng nổi nhẹ phía sau bảng giao diện 3D.',
    '3P Camera Distance': 'Khoảng cách camera góc nhìn thứ ba',
    'How far behind your player the third-person camera sits (in blocks).': 'Camera góc nhìn thứ ba cách phía sau nhân vật bao xa (tính theo khối).',
    '3P Camera Side Offset': 'Độ lệch ngang camera góc nhìn thứ ba',
    'Horizontal camera offset in Third Person. Negative puts your player on the left side of the screen.': 'Độ lệch ngang của camera ở góc nhìn thứ ba. Giá trị âm đặt nhân vật về bên trái màn hình.',
    '3P Camera Height': 'Độ cao camera góc nhìn thứ ba',
    "Vertical height of the third-person camera relative to your player's feet.": 'Độ cao của camera góc nhìn thứ ba so với chân nhân vật.',
    '3P Screen Distance': 'Khoảng cách giao diện góc nhìn thứ ba',
    'Distance from the third-person camera to the floating 3D GUI plane.': 'Khoảng cách từ camera góc nhìn thứ ba đến mặt phẳng giao diện 3D nổi.',
    '3P Screen Side Offset': 'Độ lệch ngang giao diện góc nhìn thứ ba',
    'Horizontal placement of the 3D GUI in Third Person. Negative shifts the menu to the right.': 'Vị trí ngang của giao diện 3D ở góc nhìn thứ ba. Giá trị âm dịch menu sang phải.',
    '3P Screen Height': 'Độ cao giao diện góc nhìn thứ ba',
    'Vertical placement of the 3D GUI relative to the third-person camera.': 'Vị trí dọc của giao diện 3D so với camera góc nhìn thứ ba.',
    '3P Screen Angle (Yaw)': 'Góc giao diện góc nhìn thứ ba (yaw)',
    'Rotation angle of the 3D GUI in Third Person. 180 faces straight ahead, <180 faces right, >180 faces left toward your player.': 'Góc xoay giao diện 3D ở góc nhìn thứ ba. 180 hướng thẳng về trước, dưới 180 hướng sang phải, trên 180 hướng sang trái về phía nhân vật.',
    '3P Screen Scale': 'Tỷ lệ giao diện góc nhìn thứ ba',
    'World-space size of the floating GUI panel in Third Person.': 'Kích thước trong thế giới của bảng giao diện nổi ở góc nhìn thứ ba.',
    'Camera Transition (ms)': 'Thời gian chuyển camera (ms)',
    'Duration of the smooth camera swing and GUI open/close animation in milliseconds.': 'Thời lượng chuyển động camera và hoạt ảnh mở/đóng giao diện mượt mà, tính bằng mili giây.',
    'Subdivide Large Quads': 'Chia nhỏ mặt phẳng lớn',
    'Splits large UI panels into smaller triangles to prevent perspective texture warping.': 'Chia bảng giao diện lớn thành các tam giác nhỏ để tránh biến dạng họa tiết do phối cảnh.',
    '1P Screen Distance': 'Khoảng cách giao diện góc nhìn thứ nhất',
    'Distance in front of your eyes where the 3D GUI floats in First Person mode.': 'Khoảng cách trước mắt nơi giao diện 3D nổi ở góc nhìn thứ nhất.',
    '1P Screen Scale': 'Tỷ lệ giao diện góc nhìn thứ nhất',
    'World-space size of the floating GUI panel in First Person mode.': 'Kích thước trong thế giới của bảng giao diện nổi ở góc nhìn thứ nhất.',
    '1P Screen Angle (Yaw)': 'Góc giao diện góc nhìn thứ nhất (yaw)',
    'Horizontal tilt angle of the 3D GUI in First Person mode. 180 faces straight at you.': 'Góc nghiêng ngang của giao diện 3D ở góc nhìn thứ nhất. 180 hướng thẳng về phía bạn.',
}

GYRO = {
    'options.gyro.invert_y': 'Đảo trục Y',
    'options.gyro.bank_strength': 'Độ nghiêng khi rẽ',
    'options.gyro.max_bank': 'Độ nghiêng tối đa',
}

GALAXY_PHYSICS = {'Ragdoll': 'Hình nhân vật lý'}
AMBIENTSOUNDS = {
    'Environment engine': 'Bộ máy âm thanh môi trường',
    'Play the AmbientSounds beds. Off fades the playing bed out and lets vanilla\'s music return.': 'Phát các lớp âm thanh AmbientSounds. Khi tắt, âm thanh đang phát sẽ nhỏ dần và nhạc mặc định trở lại.',
    'Environment volume': 'Âm lượng môi trường',
    'How loud the AmbientSounds beds play, 0 to 1.': 'Âm lượng các lớp âm thanh AmbientSounds, từ 0 đến 1.',
}
NAVIS_CAMERA = {
    'Zoom (hold, scroll to change)': 'Phóng to (giữ, cuộn để chỉnh)',
    'Camera distance (hold and scroll)': 'Khoảng cách camera (giữ và cuộn)',
    'Detach camera': 'Tháo rời camera',
    'Custom perspective 1': 'Góc nhìn tùy chỉnh 1',
    'Custom perspective 2': 'Góc nhìn tùy chỉnh 2',
    'Cinematic camera': 'Camera điện ảnh',
    'How far the zoom key zooms in, as a multiple of the normal view. Scroll while zooming to change it.': 'Phím phóng to tăng mức nhìn lên bao nhiêu lần so với bình thường. Cuộn khi đang phóng để thay đổi.',
    'Ease into and out of the zoom instead of jumping.': 'Phóng to và thu nhỏ từ từ thay vì đổi đột ngột.',
    'How far behind (or in front of) you the third-person camera sits. The game\'s own is 4. Hold the distance key and scroll in third person to change it.': 'Camera góc nhìn thứ ba cách phía sau (hoặc phía trước) bạn bao xa. Mặc định của game là 4. Giữ phím khoảng cách rồi cuộn để chỉnh.',
    'The farthest any camera of this mod goes, in blocks. A far camera can see around corners; some servers don\'t allow that, so check their rules before raising it.': 'Khoảng cách xa nhất của camera mod, tính bằng khối. Camera ở xa có thể nhìn qua góc khuất; một số máy chủ không cho phép, hãy kiểm tra quy định trước khi tăng.',
    'Let the detach key freeze the camera in place while you keep playing. Off by default: some servers count this as a freecam, so check their rules first.': 'Cho phép phím tháo rời giữ camera đứng yên trong khi bạn tiếp tục chơi. Mặc định tắt: một số máy chủ xem đây là camera tự do, hãy kiểm tra quy định trước.',
    'Mouse sensitivity while the cinematic camera is on: lower turns slower and smoother.': 'Độ nhạy chuột khi bật camera điện ảnh: giá trị thấp làm camera xoay chậm và mượt hơn.',
    'Eases the camera\'s position as you move: 0 is off, higher is smoother but lags more.': 'Làm mượt vị trí camera khi bạn di chuyển: 0 là tắt, giá trị cao mượt hơn nhưng trễ nhiều hơn.',
    'How far back along its view the camera sits, in blocks. Hold the distance key and scroll while in this perspective to change it.': 'Camera lùi bao xa theo hướng nhìn, tính bằng khối. Giữ phím khoảng cách và cuộn trong góc nhìn này để chỉnh.',
    'Blocks above your eyes.': 'Số khối cao hơn tầm mắt.',
    'Blocks to your right (negative: left).': 'Số khối về bên phải (giá trị âm: bên trái).',
    'Degrees the camera turns from where you look: 180 faces you.': 'Số độ camera xoay so với hướng bạn nhìn: 180 là hướng về phía bạn.',
    'Degrees the camera tilts down from where you look (negative: up).': 'Số độ camera chúi xuống so với hướng nhìn (giá trị âm: ngẩng lên).',
    'Camera back': 'Camera đã gắn',
    'Camera detached': 'Camera đã tháo rời',
    'Detached camera is off in the settings': 'Camera tháo rời đang tắt trong cài đặt',
    'Perspective %s': 'Góc nhìn %s',
    'Cinematic camera on': 'Đã bật camera điện ảnh',
    'Cinematic camera off': 'Đã tắt camera điện ảnh',
    'Zoom %s×': 'Phóng to %s×',
    'Camera distance %s': 'Khoảng cách camera %s',
    'Camera settings panel': 'Bảng cài đặt camera',
    'Navi\'s Camera': 'Camera Navi',
    'Zoom': 'Phóng to',
    'Distance': 'Khoảng cách',
    'View 1': 'Góc nhìn 1',
    'View 2': 'Góc nhìn 2',
    'Cinema': 'Điện ảnh',
    'Peek': 'Nhìn nhanh',
    'Show': 'Hiện',
    'Reset tab': 'Đặt lại thẻ',
    'Third-person distance': 'Khoảng cách góc nhìn thứ ba',
    'Smooth zoom': 'Phóng to mượt',
    'Max camera distance': 'Khoảng cách camera tối đa',
    'Detached camera': 'Camera tháo rời',
    'Cinematic sensitivity': 'Độ nhạy camera điện ảnh',
    'Movement smoothing': 'Làm mượt chuyển động',
    'Perspective 1 distance': 'Khoảng cách góc nhìn 1',
    'Perspective 1 height': 'Độ cao góc nhìn 1',
    'Perspective 1 side': 'Độ lệch ngang góc nhìn 1',
    'Perspective 1 turn': 'Góc xoay góc nhìn 1',
    'Perspective 1 tilt': 'Góc nghiêng góc nhìn 1',
    'Perspective 2 distance': 'Khoảng cách góc nhìn 2',
    'Perspective 2 height': 'Độ cao góc nhìn 2',
    'Perspective 2 side': 'Độ lệch ngang góc nhìn 2',
    'Perspective 2 turn': 'Góc xoay góc nhìn 2',
    'Perspective 2 tilt': 'Góc nghiêng góc nhìn 2',
}

MOD_LOCALES = {
    'bodymotion': ('assets/bodymotion/lang/vi_vn.json', BODYMOTION),
    'spatial_gui': ('assets/spatial_gui/lang/vi_vn.json', SPATIAL_GUI),
    'gyro': ('assets/gyro/lang/vi_vn.json', GYRO),
    'galaxy_physics': ('assets/galaxy_physics/lang/vi_vn.json', GALAXY_PHYSICS),
    'ambientsounds': ('assets/ambientsounds/lang/vi_vn.json', AMBIENTSOUNDS),
    'navis_camera': ('assets/navis_camera/lang/vi_vn.json', NAVIS_CAMERA),
}


def main():
    catalog = json.loads(CATALOG.read_text(encoding='utf-8'))
    by_id = {entry['id']: entry for entry in catalog if entry.get('id') in MOD_LOCALES}
    for mod, (locale_path, translations) in MOD_LOCALES.items():
        entry = by_id[mod]
        path = ROOT / 'mods/horizon' / entry['file']
        with zipfile.ZipFile(path, 'r') as original:
            files = {info.filename: (info, original.read(info.filename))
                     for info in original.infolist() if not info.is_dir()}
        english_path = locale_path.replace('vi_vn', 'en_us')
        if mod == 'gyro':
            english = dict.fromkeys(translations, '')
        else:
            english = json.loads(files[english_path][1].decode('utf-8'))
        if mod == 'gyro':
            source_text = files['src/lib.rs'][1].decode('utf-8')
            if not all(key in source_text for key in translations):
                raise SystemExit(f'{mod}: a localized setting key is absent from source')
        else:
            missing = sorted(set(english.values()) - set(translations))
            if missing:
                raise SystemExit(f'{mod}: untranslated English strings: {missing}')
            extra = sorted(set(translations) - set(english.values()))
            if extra:
                raise SystemExit(f'{mod}: unused translations: {extra}')
            locale = {key: translations[value] for key, value in english.items()}
            locale_bytes = (json.dumps(locale, ensure_ascii=False, indent=2) + '\n').encode('utf-8')
            files[locale_path] = (None, locale_bytes)
        if mod == 'gyro':
            locale_bytes = (json.dumps(translations, ensure_ascii=False, indent=2) + '\n').encode('utf-8')
            files[locale_path] = (None, locale_bytes)
        temp = path.with_suffix('.tmp')
        with zipfile.ZipFile(temp, 'w', compression=zipfile.ZIP_DEFLATED) as updated:
            for name in sorted(files):
                old, content = files[name]
                if old is None:
                    info = zipfile.ZipInfo(name, (1980, 1, 1, 0, 0, 0))
                    info.compress_type = zipfile.ZIP_DEFLATED
                    info.external_attr = 0o100644 << 16
                else:
                    info = old
                updated.writestr(info, content)
        temp.replace(path)
        data = path.read_bytes()
        entry['size'] = len(data)
        entry['sha256'] = hashlib.sha256(data).hexdigest()
        print(f'{mod}: wrote {locale_path} ({len(translations)} translations)')
    CATALOG.write_text(json.dumps(catalog, indent=1, ensure_ascii=False) + '\n', encoding='utf-8')


if __name__ == '__main__':
    main()
