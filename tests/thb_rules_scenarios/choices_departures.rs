//! Moving a creature with a specific counter can return its new incarnation.
use crate::support::*;
use crate::thb::branch;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const MARKED: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            kinds: 1,
            destinations: &[Zone::Graveyard, Zone::Exile],
            counters: DepartureCounters::Kind(CounterKind::Coin),
            ..DepartureRule::ANY
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnEventCard(ReturnSpec::YOUR_CONTROL)],
    }],
    ..CardRules::EMPTY
};
#[test]
fn simultaneous_observer_loss_still_returns_the_exact_death_or_exile_arrival() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &MARKED)]);
    for destination in [Zone::Graveyard, Zone::Exile] {
        let p = Player::P1;
        let mut g = scenario(p);
        if destination == Zone::Exile {
            put(&mut g, p, "Rest in Peace", Zone::Battlefield);
        }
        let source = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let marked = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
        let other = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        g.add_counter(marked, CounterKind::Coin, 1);
        g.add_counter(other, CounterKind::PlusOne, 1);
        let wrath = put(&mut g, p, "Day of Judgment", Zone::Hand);
        cast(&mut g, wrath, None);
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        assert_eq!(g.object_view(source).zone, destination);
        assert_eq!(g.object_view(marked).zone, destination);
        assert_eq!(g.state.stack.len(), 1);
        let mut stale = g.clone();
        stale.move_object(marked, Zone::Hand);
        stale.move_object(marked, destination);
        settle(&mut stale);
        assert_eq!(stale.object_view(marked).zone, destination);
        act(&mut g, Action::Pass);
        branch(&mut g, Action::Pass);
        let returned = g.object_view(marked);
        assert_eq!(
            (returned.zone, returned.controller),
            (Zone::Battlefield, p),
            "{destination:?}"
        );
        assert_eq!(returned.counters.get(CounterKind::Coin), 0);
        assert_eq!(g.object_view(other).zone, destination);
    }
}
