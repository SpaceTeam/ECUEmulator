use liquidcan::payloads::{CanDataValue, ParameterSetConfirmationPayload, ParameterSetStatus};
use liquidcan::CanMessage;
use ECUEmulator::can_manager::notification_for_server;

fn confirmation(status: ParameterSetStatus) -> CanMessage {
    CanMessage::ParameterSetConfirmation {
        payload: ParameterSetConfirmationPayload {
            parameter_id: 1,
            status,
            value: CanDataValue::UInt16(42),
        },
    }
}

#[test]
fn server_is_told_that_another_node_changed_a_parameter() {
    let notification = notification_for_server(&confirmation(ParameterSetStatus::Success));

    let Some(CanMessage::ParameterSetConfirmation { payload }) = notification else {
        panic!("Expected ParameterSetConfirmation");
    };
    assert_eq!(payload.parameter_id, 1);
    assert_eq!(payload.status, ParameterSetStatus::NodeToNodeModification);
    assert_eq!(payload.value, CanDataValue::UInt16(42));
}

#[test]
fn server_is_not_told_about_rejected_writes_of_other_nodes() {
    for status in [
        ParameterSetStatus::ParameterLocked,
        ParameterSetStatus::InvalidParameterID,
    ] {
        assert!(notification_for_server(&confirmation(status)).is_none());
    }
}
