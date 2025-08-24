mod application {
    use thiserror::Error;
    use std::time::Duration;
    use subenum::subenum;

    /// This enum uses sub-enums to "Tag" is variants. Enum variants that share a tag can be
    /// converted between each other. This is extremely useful for error enumeration.
    ///
    /// I can imagine this being useful for having a large enumeration of all faults an application
    /// can have. That is, the top level enum (the parent) should rarely be used. Instead, it is 
    /// merely a container for subsets of variants for different uses in the application.
    ///
    /// Consider the following. We have a server that has reshedulable and unreshedulable
    /// errors (from the perspective of the client). We can tag some of our errors with the
    /// appropriate keys (`Server`, `Reschedulable`), etc. 
    /// 
    ///
    /// When we return a server error we can attempt to convert that variable into a `Reschedulable`
    /// enum. If this succeeds we know the error is reshedulable. Likewise, if it does not we know
    /// it is not reshedulable. Better still, our API only registers the variants tagged `Server`
    /// and need never be exposed to the `Reschedulable` or `Unschedulable` errors.
    ///
    /// ```rust
    /// let err = Server::ResourceBusy;
    /// assert!(Fault::is_reshedulable(err));
    ///
    /// let err = Server::ArgumentsInvalid;
    /// assert!(!Fault::is_reshedulable(err));
    /// ```
    /// It also works with ThisError.
    #[subenum(Server, Client, FileSystem, Queue, Reschedulable, Unschedulable)]
    #[derive(Error, Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Fault<'a> {

        #[error("Message expired on {0:?}")]
        #[subenum(Server, Client, Reschedulable)]
        MessageExpired(Duration),

        #[error("Unable to process message")]
        #[subenum(Server, Client, Unschedulable)]
        MessageInvalid,

        #[error("Requested application rejected provided arguments")]
        #[subenum(Server, Unschedulable)]
        ArgumentsInvalid,

        #[subenum(Server, Unschedulable)]
        #[error("The requested application does not exist or is invalid: {0}")]
        ApplicationInvalid(&'a str),

        /// This error is used to indicate that the received message requests a resource that is
        /// not valid. 
        /// _Reschedulable_: This is denoted reshedulable because a resubmitted request may be
        /// successful with a different resource
        #[error("The requested resource does not exist or is invalid")]
        #[subenum(FileSystem, Queue, Reschedulable)]
        ResourceInvalid,

        #[error("The requested resource is not able to process requests")]
        #[subenum(Server, Queue, Reschedulable)]
        ResourceUnavailable,

        #[error("The requested resource is busy processing other requests")]
        #[subenum(Server, Queue, Reschedulable)]
        ResourceBusy,
    }
    impl<'a> Fault<'a> {
        /// Uses the property that the `subenum` crate implements traits such that the
        /// sub-enums can be converted into, and from, the super-set of them (i.e. the parent).
        /// The implementation below is equivalent to the following:
        /// ```no_run
        /// let a: Fault = error.into().unwrap();
        /// let b: T = a.into();
        /// b.is_ok()
        ///
        /// ```
        #[allow(unused)]
        pub fn is_reshedulable<T>(error: T) -> bool 
        where T: TryInto<Fault<'a>> + std::fmt::Debug{
            error.try_into()
                .ok()
                .is_some_and(|f: Fault| {
                    Reschedulable::try_from(f).is_ok()
                })
        }
    }
} 

fn main() {
}
