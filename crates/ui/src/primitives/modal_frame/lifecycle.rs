//! The modal frame's lifecycle (ADR-0034 §3) as a state machine with no
//! browser in it: what happened goes in, and what the frame must do comes out.

/// Where the frame's `<dialog>` is. Only `Closed` has none in the DOM.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Phase {
    #[default]
    Closed,
    /// Rendered, but not yet reported mounted, so not shown.
    Mounting,
    Open,
    Exiting,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Event {
    /// The owner's `open`, heard each time the frame has changed. The same one
    /// again, while the user's request to close waits, is the owner declining it.
    Wanted(bool),
    Mounted,
    /// Escape, the close dot or the backdrop.
    UserAsked,
    /// The exit's `transitionend`, or its timeout.
    ExitFinished,
    /// The `<dialog>` closed, and the frame did not close it.
    ClosedByBrowser,
    ShowFailed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Effect {
    /// Remember focus, show the dialog, lock scroll and focus the dialog.
    Show,
    AskToClose,
    StartExit,
    CancelExit,
    /// Close the dialog, unlock scroll and give focus back.
    Finish,
    ReportAfterClose,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Lifecycle {
    phase: Phase,
    wanted: bool,
    closed_by_user: bool,
}

impl Lifecycle {
    pub(super) fn phase(self) -> Phase {
        self.phase
    }

    pub(super) fn step(&mut self, event: Event) -> Vec<Effect> {
        if let Event::Wanted(wanted) = event
            && std::mem::replace(&mut self.wanted, wanted) == wanted
        {
            // Still wanted open: if the user asked to close, the owner declined.
            self.closed_by_user &= !wanted;
            return Vec::new();
        }
        match (self.phase, event) {
            (Phase::Closed, Event::Wanted(true)) => self.phase = Phase::Mounting,
            (Phase::Mounting, Event::Wanted(false)) => self.phase = Phase::Closed,
            (Phase::Mounting, Event::Mounted) => {
                self.phase = Phase::Open;
                return vec![Effect::Show];
            }
            (Phase::Open, Event::UserAsked) => {
                self.closed_by_user = true;
                return vec![Effect::AskToClose];
            }
            (Phase::Open, Event::Wanted(false)) => {
                self.phase = Phase::Exiting;
                return vec![Effect::StartExit];
            }
            (Phase::Exiting, Event::Wanted(true)) => {
                self.phase = Phase::Open;
                self.closed_by_user = false;
                return vec![Effect::CancelExit];
            }
            (Phase::Exiting, Event::ExitFinished | Event::ClosedByBrowser) => return self.finish(),
            // Closed under the frame, for example by an Escape the browser
            // would not let it cancel (`platform::dialog`).
            (Phase::Open, Event::ClosedByBrowser) => {
                self.closed_by_user = true;
                return [vec![Effect::AskToClose], self.finish()].concat();
            }
            (Phase::Open, Event::ShowFailed) => {
                return [vec![Effect::AskToClose], self.finish()].concat();
            }
            _ => {}
        }
        Vec::new()
    }

    fn finish(&mut self) -> Vec<Effect> {
        self.phase = Phase::Closed;
        let mut effects = vec![Effect::Finish];
        if std::mem::take(&mut self.closed_by_user) {
            effects.push(Effect::ReportAfterClose);
        }
        effects
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(lifecycle: &mut Lifecycle, events: &[Event]) -> Vec<Effect> {
        events
            .iter()
            .flat_map(|&event| lifecycle.step(event))
            .collect()
    }

    #[test]
    fn a_closed_frame_mounts_the_dialog_when_wanted_and_shows_it_once_mounted() {
        let mut frame = Lifecycle::default();
        assert_eq!(frame.phase(), Phase::Closed);

        assert_eq!(run(&mut frame, &[Event::Wanted(true)]), []);
        assert_eq!(frame.phase(), Phase::Mounting);

        assert_eq!(run(&mut frame, &[Event::Mounted]), [Effect::Show]);
        assert_eq!(frame.phase(), Phase::Open);
    }

    fn open() -> Lifecycle {
        let mut frame = Lifecycle::default();
        run(&mut frame, &[Event::Wanted(true), Event::Mounted]);
        frame
    }

    #[test]
    fn a_user_close_asks_the_owner_plays_the_exit_and_reports_after_close_once() {
        let mut frame = open();
        assert_eq!(frame.step(Event::UserAsked), [Effect::AskToClose]);
        assert_eq!(frame.phase(), Phase::Open, "the owner decides");

        assert_eq!(frame.step(Event::Wanted(false)), [Effect::StartExit]);
        assert_eq!(frame.phase(), Phase::Exiting);

        assert_eq!(
            frame.step(Event::ExitFinished),
            [Effect::Finish, Effect::ReportAfterClose]
        );
        assert_eq!(frame.phase(), Phase::Closed);
        assert_eq!(
            frame.step(Event::ExitFinished),
            [],
            "the timeout after the transitionend, or the other way round"
        );
    }

    /// #306: the owner answers a request by `Wanted`. One that keeps `open`
    /// says so again, and the request is over: a close it makes later is its own.
    #[test]
    fn a_declined_dismissal_does_not_make_a_later_close_the_users() {
        let mut frame = open();
        assert_eq!(frame.step(Event::UserAsked), [Effect::AskToClose]);
        assert_eq!(frame.step(Event::Wanted(true)), [], "the owner declines");
        assert_eq!(frame.phase(), Phase::Open);

        assert_eq!(frame.step(Event::Wanted(false)), [Effect::StartExit]);
        assert_eq!(
            frame.step(Event::ExitFinished),
            [Effect::Finish],
            "the owner closed it, not the dismissal it declined"
        );
    }

    #[test]
    fn a_dismissal_after_a_declined_one_is_the_users_again() {
        let mut frame = open();
        run(&mut frame, &[Event::UserAsked, Event::Wanted(true)]);
        assert_eq!(frame.step(Event::UserAsked), [Effect::AskToClose]);
        assert_eq!(frame.step(Event::Wanted(false)), [Effect::StartExit]);
        assert_eq!(
            frame.step(Event::ExitFinished),
            [Effect::Finish, Effect::ReportAfterClose]
        );
    }

    #[test]
    fn a_close_the_owner_makes_itself_reports_nothing() {
        let mut frame = open();
        assert_eq!(frame.step(Event::Wanted(false)), [Effect::StartExit]);
        assert_eq!(frame.step(Event::ExitFinished), [Effect::Finish]);
    }

    #[test]
    fn a_transition_that_ends_while_the_dialog_is_open_does_not_close_it() {
        let mut frame = open();
        assert_eq!(frame.step(Event::ExitFinished), []);
        assert_eq!(frame.phase(), Phase::Open);
    }

    #[test]
    fn closed_before_the_dialog_mounted_there_is_nothing_to_exit() {
        let mut frame = Lifecycle::default();
        run(&mut frame, &[Event::Wanted(true)]);
        assert_eq!(frame.step(Event::Wanted(false)), []);
        assert_eq!(frame.phase(), Phase::Closed);
        assert_eq!(frame.step(Event::Mounted), []);
    }

    #[test]
    fn a_second_user_close_during_the_exit_changes_nothing() {
        let mut frame = open();
        frame.step(Event::Wanted(false));
        assert_eq!(frame.step(Event::UserAsked), []);
        assert_eq!(
            frame.step(Event::ExitFinished),
            [Effect::Finish],
            "the owner started this close, so Escape during its exit does not make it the user's"
        );
    }

    #[test]
    fn reopened_during_its_exit_it_stays_open_and_forgets_the_user_close() {
        let mut frame = open();
        run(&mut frame, &[Event::UserAsked, Event::Wanted(false)]);
        assert_eq!(frame.step(Event::Wanted(true)), [Effect::CancelExit]);
        assert_eq!(frame.phase(), Phase::Open);
        assert_eq!(frame.step(Event::ExitFinished), []);
        assert_eq!(
            run(&mut frame, &[Event::Wanted(false), Event::ExitFinished]),
            [Effect::StartExit, Effect::Finish]
        );
    }

    #[test]
    fn a_dialog_the_browser_closes_while_open_is_a_user_close_with_no_exit() {
        let mut frame = open();
        assert_eq!(
            frame.step(Event::ClosedByBrowser),
            [Effect::AskToClose, Effect::Finish, Effect::ReportAfterClose]
        );
        assert_eq!(frame.phase(), Phase::Closed);
        assert_eq!(frame.step(Event::Wanted(false)), [], "the owner agrees");
        assert_eq!(frame.step(Event::ClosedByBrowser), []);
    }

    #[test]
    fn a_dialog_the_browser_closes_during_its_exit_finishes_at_once() {
        let mut users = open();
        run(&mut users, &[Event::UserAsked, Event::Wanted(false)]);
        assert_eq!(
            users.step(Event::ClosedByBrowser),
            [Effect::Finish, Effect::ReportAfterClose]
        );

        let mut owners = open();
        owners.step(Event::Wanted(false));
        assert_eq!(owners.step(Event::ClosedByBrowser), [Effect::Finish]);
    }

    #[test]
    fn a_dialog_that_cannot_be_shown_is_given_up_without_reporting_a_close() {
        let mut frame = open();
        assert_eq!(
            frame.step(Event::ShowFailed),
            [Effect::AskToClose, Effect::Finish]
        );
        assert_eq!(frame.phase(), Phase::Closed);
    }

    #[test]
    fn hearing_the_same_wish_again_does_nothing() {
        let mut frame = open();
        frame.step(Event::ClosedByBrowser);
        assert_eq!(
            frame.step(Event::Wanted(true)),
            [],
            "the owner never changed its mind, so the dialog does not come back"
        );
        assert_eq!(frame.phase(), Phase::Closed);

        run(&mut frame, &[Event::Wanted(false), Event::Wanted(true)]);
        assert_eq!(frame.phase(), Phase::Mounting);
    }
}
