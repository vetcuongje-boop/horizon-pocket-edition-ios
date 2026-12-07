// first_person::HandSway::to_world RETURN (pinned): the hands' view space with Actions & Stuff PE's pose
// of this frame put on.
fn actions_stuff_pe_to_world(value: glam::Mat4) -> glam::Mat4 {
    crate::first_person::actions_stuff::apply(value)
}
