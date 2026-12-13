// Baritone's row in Options > Mods.
fn baritone_listed(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    use crate::game::baritone;
    // Horizon PE: the row in Vietnamese while the game is.
    let description = if horizon_client::lang::code()
        .to_ascii_lowercase()
        .starts_with("vi")
    {
        "Bot tìm đường: tự đi, đào và xây tới mục tiêu bạn ra lệnh trong chat \
         (#goto, #mine, #follow, #stop); cài đặt ở trang này và bằng #setting."
    } else {
        baritone::DESCRIPTION
    };
    mods.push(crate::game::native_hooks::NativeMod {
        id: baritone::ID.into(),
        title: format!("Baritone {}", baritone::VERSION),
        description: description.into(),
        keys: Vec::new(),
    });
}
