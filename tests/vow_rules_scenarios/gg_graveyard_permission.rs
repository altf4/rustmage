use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const MARKER: CounterKind = CounterKind::Collection;
const GROUP: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 2,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::PlayOwnedExileWithCounter(MARKER)],
}];
const OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PermanentCardEntersYourGraveyardFromLibrary,
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileGraveyardArrivalWithCounter(MARKER)],
    }],
    static_groups: GROUP,
    extras: &CardExtras {
        static_ability_groups: GROUP,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const MILL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Mill(
            PlayerSet::Controller,
            MillAmount::Fixed(3),
        )],
    ),
    ..CardRules::EMPTY
};
#[test]
fn each_milled_permanent_gets_its_own_trigger_and_live_permission_uses_owner_and_current_counter() {
    let p = Player::P0;
    let _r = fixture_rules::activate(&[(Card::HillGiant, &OBSERVER), (Card::Shock, &MILL)]);
    let mut g = scenario(p);
    let provider = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let land = put(&mut g, p, "Plains", Zone::Library);
    let nonpermanent = put(&mut g, p, "Opt", Zone::Library);
    let bear = put(&mut g, p, "Bear Cub", Zone::Library);
    let foreign = put(&mut g, p.other(), "Grizzly Bears", Zone::Exile);
    g.add_counter(foreign, MARKER, 1);
    let unrelated = put(&mut g, p, "Grizzly Bears", Zone::Exile);
    g.add_counter(unrelated, MARKER, 1);
    let mill = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, mill, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    assert_eq!(g.state.stack.len(), 2);
    let mut stale = g.clone();
    stale.move_object(land, Zone::Exile);
    stale.move_object(land, Zone::Graveyard);
    stale.move_object(provider, Zone::Hand);
    settle(&mut stale);
    assert_eq!(stale.object_view(land).zone, Zone::Graveyard);
    assert_eq!(stale.object_view(bear).zone, Zone::Exile);
    assert_eq!(stale.counter_count(bear, MARKER), 1);
    reject(&mut stale, Action::AnnounceCast { card: bear });
    settle(&mut g);
    assert_eq!(g.object_view(nonpermanent).zone, Zone::Graveyard);
    assert_eq!(g.counter_count(land, MARKER), 1);
    assert_eq!(g.counter_count(bear, MARKER), 1);
    reject(&mut g, Action::AnnounceCast { card: foreign });
    assert!(
        g.legal_actions().iter().any(
            |a| matches!(a,Action::Cast{card,..}|Action::AnnounceCast{card} if *card==unrelated)
        )
    );
    let saved = g.snapshot();
    let action = Action::PlayLand { card: land };
    let i = g.legal_actions().iter().position(|a| a == &action).unwrap();
    let mut indexed = g.clone();
    indexed.apply_index(p, indexed.revision(), i).unwrap();
    act(&mut g, action);
    assert_eq!(g.snapshot(), indexed.snapshot());
    assert_eq!(g.object_view(land).zone, Zone::Battlefield);
    assert_eq!(g.counter_count(land, MARKER), 0);
    g.restore(&saved).unwrap();
    g.record_control(g.object_ref(provider), p.other(), None);
    reject(&mut g, Action::PlayLand { card: land });
    let second = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    cast(&mut g, bear, None);
    settle(&mut g);
    assert!(g.on_battlefield(bear));
    assert!(g.on_battlefield(second));
}
