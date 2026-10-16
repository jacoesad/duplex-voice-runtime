use std::fmt;

macro_rules! numeric_id {
    ($name:ident, $value:ty) => {
        #[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
        pub struct $name($value);

        impl $name {
            pub const fn new(value: $value) -> Self {
                Self(value)
            }

            pub const fn value(self) -> $value {
                self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(formatter)
            }
        }
    };
}

numeric_id!(SessionId, u64);
numeric_id!(MainRound, u32);
numeric_id!(RequestId, u64);
numeric_id!(InputRevision, u32);
numeric_id!(Generation, u64);

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct DialogIdentity {
    session_id: SessionId,
    main_round: MainRound,
    request_id: RequestId,
    input_revision: InputRevision,
    generation: Generation,
}

impl DialogIdentity {
    pub const fn new(
        session_id: SessionId,
        main_round: MainRound,
        request_id: RequestId,
        input_revision: InputRevision,
        generation: Generation,
    ) -> Self {
        Self {
            session_id,
            main_round,
            request_id,
            input_revision,
            generation,
        }
    }

    pub const fn session_id(self) -> SessionId {
        self.session_id
    }

    pub const fn main_round(self) -> MainRound {
        self.main_round
    }

    pub const fn request_id(self) -> RequestId {
        self.request_id
    }

    pub const fn input_revision(self) -> InputRevision {
        self.input_revision
    }

    pub const fn generation(self) -> Generation {
        self.generation
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct DeliveryIdentity {
    session_id: SessionId,
    main_round: MainRound,
    request_id: RequestId,
    input_revision: InputRevision,
}

impl DeliveryIdentity {
    pub const fn new(
        session_id: SessionId,
        main_round: MainRound,
        request_id: RequestId,
        input_revision: InputRevision,
    ) -> Self {
        Self {
            session_id,
            main_round,
            request_id,
            input_revision,
        }
    }

    pub const fn session_id(self) -> SessionId {
        self.session_id
    }

    pub const fn main_round(self) -> MainRound {
        self.main_round
    }

    pub const fn request_id(self) -> RequestId {
        self.request_id
    }

    pub const fn input_revision(self) -> InputRevision {
        self.input_revision
    }
}

impl From<DialogIdentity> for DeliveryIdentity {
    fn from(identity: DialogIdentity) -> Self {
        Self::new(
            identity.session_id(),
            identity.main_round(),
            identity.request_id(),
            identity.input_revision(),
        )
    }
}
