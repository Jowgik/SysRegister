//! Why a connection was not served to its end.

/// What a connection that was not served to its end came to.
#[derive(Debug)]
pub enum Unserved {
    /// The client sent no byte within the read deadline.
    Silent,
    /// The client took no byte of its answer: within the read deadline when it was turned away, for the idle time when it was served.
    Untaken,
    /// The socket failed.
    Socket(std::io::Error),
    /// The connection failed as hyper served it.
    Failed(hyper::Error),
}
