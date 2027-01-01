use common_domain::Error;

#[test]
fn display_messages() {
    assert_eq!(Error::InvalidArgument.to_string(), "invalid argument");
    assert_eq!(Error::InvalidState.to_string(), "invalid state");
    assert_eq!(Error::Unavailable.to_string(), "resource unavailable");
    assert_eq!(Error::Rejected.to_string(), "command rejected");
    assert_eq!(Error::InvalidData.to_string(), "invalid data");
    assert_eq!(Error::Storage.to_string(), "storage failure");
    assert_eq!(Error::Network.to_string(), "network failure");
    assert_eq!(Error::Timeout.to_string(), "operation timed out");
    assert_eq!(Error::NotFound.to_string(), "not found");
    assert_eq!(Error::Cancelled.to_string(), "operation cancelled");
    assert_eq!(Error::Protocol.to_string(), "protocol error");
    assert_eq!(Error::Unsupported.to_string(), "unsupported operation");
}
