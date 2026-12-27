use liquidcan::{CanMessageId, NODE_ID_BROADCAST, NODE_ID_SERVER};
use ECUEmulator::message_handling::is_addressed_to;

#[test]
fn node_only_accepts_its_own_and_broadcast_messages() {
    let from_server_to = |receiver_id| {
        CanMessageId::new()
            .with_sender_id(NODE_ID_SERVER)
            .with_receiver_id(receiver_id)
    };

    assert!(is_addressed_to(from_server_to(5), 5));
    assert!(is_addressed_to(from_server_to(NODE_ID_BROADCAST), 5));
    assert!(!is_addressed_to(from_server_to(6), 5));
}
