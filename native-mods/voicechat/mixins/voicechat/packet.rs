// A play packet from the server: the voice chat's custom payloads go to the
// voice chat (the game ignores them either way).
// Horizon PE: heard through the old hook point every play packet passes before the game
// handles it (`native_client_packet_old`), as `handle_packet` is no more.
fn voicechat_packet(packet: &horizon_protocol::packets::play::Clientbound) {
    if let horizon_protocol::packets::play::Clientbound::CustomPayload(p) = packet {
        voicechat_engine::payload(&p.channel, &p.data);
    }
}
