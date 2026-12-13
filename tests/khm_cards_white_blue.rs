use rustmage as _;

mod support;

#[path = "khm_cards_white_blue/angels.rs"]
mod angels;
#[path = "khm_cards_white_blue/attachments.rs"]
mod attachments;
#[path = "khm_cards_white_blue/blue_spells.rs"]
mod blue_spells;

#[path = "khm_cards_white_blue/combat.rs"]
mod combat;
#[path = "khm_cards_white_blue/demon.rs"]
mod demon;
#[path = "khm_cards_white_blue/foretell.rs"]
mod foretell;
#[path = "khm_cards_white_blue/modal_gods.rs"]
mod modal_gods;
#[path = "khm_cards_white_blue/snow.rs"]
mod snow;

fn until(
    g: &mut rustmage_core::engine::Game,
    ready: impl Fn(&rustmage_core::engine::Game) -> bool,
) {
    use rustmage_core::engine::*;
    for _ in 0..128 {
        if ready(g) {
            return;
        }
        if g.state.pending == Pending::Damage {
            let range = g.damage_assignment_range().unwrap();
            support::act(
                g,
                Action::AssignDamage {
                    target: range.target,
                    amount: range.maximum,
                },
            );
        } else {
            support::choose(g, |action| {
                matches!(
                    action,
                    Action::Pass
                        | Action::FinishAttackers
                        | Action::FinishBlockers
                        | Action::PutTrigger { .. }
                )
            });
        }
    }
    panic!("expected decision before the turn cutoff");
}
