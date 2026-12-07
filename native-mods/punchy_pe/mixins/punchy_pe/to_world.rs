// first_person::HandSway::to_world RETURN (pinned): the hands' view space with Punchy PE's pose
// of this frame put on.
fn punchy_pe_to_world(value: glam::Mat4) -> glam::Mat4 {
    crate::first_person::punchy_pe::apply(value)
}
