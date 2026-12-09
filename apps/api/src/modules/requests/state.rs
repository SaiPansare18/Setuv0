// Request state machine. Every status change goes through `check_transition`.
// Illegal moves return an error, which the handler maps to HTTP 409.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Submitted,
    ChangesRequested,
    Revised,
    Accepted,
    Rejected,
    Confirmed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Actor {
    Organizer,
    Sponsor,
}

#[derive(Debug, PartialEq, Eq)]
pub enum TransitionError {
    Illegal,
    WrongActor,
    NoteRequired,
}

// Checks one move. A note is required for rejection and change requests.
pub fn check_transition(
    from: Status,
    to: Status,
    actor: Actor,
    note: Option<&str>,
) -> Result<(), TransitionError> {
    let allowed_actor = match (from, to) {
        (Status::Submitted, Status::Accepted)
        | (Status::Submitted, Status::Rejected)
        | (Status::Submitted, Status::ChangesRequested)
        | (Status::Revised, Status::Accepted)
        | (Status::Revised, Status::Rejected) => Actor::Sponsor,
        (Status::ChangesRequested, Status::Revised) => Actor::Organizer,
        _ => return Err(TransitionError::Illegal),
    };

    if actor != allowed_actor {
        return Err(TransitionError::WrongActor);
    }

    let needs_note = matches!(to, Status::Rejected | Status::ChangesRequested);
    if needs_note && note.map_or(true, |n| n.trim().is_empty()) {
        return Err(TransitionError::NoteRequired);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sponsor_can_accept_submitted() {
        assert_eq!(
            check_transition(Status::Submitted, Status::Accepted, Actor::Sponsor, None),
            Ok(())
        );
    }

    #[test]
    fn organizer_cannot_accept() {
        assert_eq!(
            check_transition(Status::Submitted, Status::Accepted, Actor::Organizer, None),
            Err(TransitionError::WrongActor)
        );
    }

    #[test]
    fn rejection_needs_a_note() {
        assert_eq!(
            check_transition(Status::Submitted, Status::Rejected, Actor::Sponsor, None),
            Err(TransitionError::NoteRequired)
        );
    }

    #[test]
    fn accepted_cannot_go_back_to_submitted() {
        assert_eq!(
            check_transition(Status::Accepted, Status::Submitted, Actor::Sponsor, None),
            Err(TransitionError::Illegal)
        );
    }
}
