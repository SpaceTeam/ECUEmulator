use crate::can_manager;
use liquidcan::payloads::ParameterSetStatus;
use liquidcan::raw_can_message::CanMessagePriority;
use liquidcan::{CanMessage, CanMessageId, NODE_ID_SERVER};
use socketcan::CanFdSocket;

pub mod errors;
pub mod socket_manager;

fn make_message_id(receiver_id: u8, sender_id: u8) -> CanMessageId {
    CanMessageId::new()
        .with_receiver_id(receiver_id)
        .with_sender_id(sender_id)
        .with_priority(CanMessagePriority::Low)
}

/// What the server has to be told about a response to another node, if anything.
pub fn notification_for_server(response: &CanMessage) -> Option<CanMessage> {
    match response {
        // Rejected writes only concern the node that requested them, since nothing changed.
        CanMessage::ParameterSetConfirmation { payload }
            if payload.status == ParameterSetStatus::Success =>
        {
            let mut payload = payload.clone();
            payload.status = ParameterSetStatus::NodeToNodeModification;
            Some(CanMessage::ParameterSetConfirmation { payload })
        }
        CanMessage::ParameterSetLockConfirmation { .. } => Some(response.clone()),
        _ => None,
    }
}

pub fn send_messages(
    socket: &mut CanFdSocket,
    sender_id: u8,
    receiver_id: u8,
    messages: Vec<liquidcan::CanMessage>,
) {
    for msg in messages {
        let id = make_message_id(receiver_id, sender_id);
        if let Err(err) = can_manager::socket_manager::send_frame(socket, id, msg.clone()) {
            eprintln!("Error sending CAN FD frame: {err:?}");
        }
        if receiver_id == NODE_ID_SERVER {
            continue;
        }
        if let Some(notification) = notification_for_server(&msg) {
            let server_msg_id = make_message_id(NODE_ID_SERVER, sender_id);
            if let Err(err) =
                can_manager::socket_manager::send_frame(socket, server_msg_id, notification)
            {
                eprintln!("Error sending CAN FD frame to server: {err:?}");
            }
        }
    }
}
