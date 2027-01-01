//! CR 508.1j. The order of attack costs determines which permanents see payment.
use crate::{forks::branch, support::*};
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;

#[test]
fn returning_lockdown_before_exertion_restores_the_scavenger_in_time() {
    let mut g = scenario(P);
    let scavenger = put(&mut g, P, "Battlefield Scavenger", Zone::Battlefield);
    let lockdown = put(&mut g, P, "Temporary Lockdown", Zone::Hand);
    cast(&mut g, lockdown, None);
    settle(&mut g);
    assert_eq!(g.object_view(scavenger).zone, Zone::Exile);

    let serpent = put(&mut g, P, "Floodtide Serpent", Zone::Battlefield);
    let walker = put(&mut g, P, "Gust Walker", Zone::Battlefield);
    let draw = put(&mut g, P, "Island", Zone::Library);
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for card in [serpent, walker] {
        act(&mut g, Action::Attack { card });
    }
    act(&mut g, Action::FinishAttackers);
    act(&mut g, Action::ChooseAttackExert { exert: true });
    assert!(g.observe(P).exertions.is_none());
    let object = g.object_ref(lockdown);
    branch(&mut g, Action::ChooseAttackReturn { object });

    assert_eq!(g.object_view(lockdown).zone, Zone::Hand);
    assert!(g.on_battlefield(scavenger));
    assert_eq!(g.state.attackers.len(), 2);
    assert_eq!(
        g.state.stack.len() + g.state.ordering_triggers.len(),
        2,
        "both the returned Scavenger and the exerted Walker must trigger"
    );
    let id = g
        .state
        .ordering_triggers
        .iter()
        .find(|trigger| trigger.source.unwrap().object == g.object_ref(walker))
        .unwrap()
        .id;
    act(&mut g, Action::PutTrigger { id });
    assert_eq!(
        g.state.stack.last().unwrap().source.unwrap().object,
        g.object_ref(scavenger)
    );
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Discard { card: lockdown });
    settle(&mut g);
    assert_eq!(g.object_view(lockdown).zone, Zone::Graveyard);
    assert_eq!(g.object_view(draw).zone, Zone::Hand);
    assert_eq!(stats(&g, walker), (3, 3));
    assert!(g.keywords(walker).contains(Keywords::FLYING));
}
