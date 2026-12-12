use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const ADJUST: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 0,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[Instruction::AdjustEachTargetCounterKind],
    ),
    ..CardRules::EMPTY
};
const NO_COUNTERS: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::CounterProhibition(1)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn choose_each_kind_independently_and_commit_the_counter_changes_together() {
    let player = Player::P0;
    let _rules = fixture_rules::activate(&[(Card::Shock, &ADJUST), (Card::Forest, &NO_COUNTERS)]);
    let mut game = scenario(player);
    let target = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let object = game.object_ref(target);
    let spell = spawn(&mut game, player, Card::Shock, Zone::Hand);
    game.add_counter(target, CounterKind::PlusOne, 1);
    game.add_counter(target, CounterKind::Stun, 1);
    game.add_counter(target, CounterKind::Charge, 2);
    cast(&mut game, spell, Some(Target::Card(target)));
    let mut prohibited = game.clone();
    spawn(&mut prohibited, player, Card::Forest, Zone::Battlefield);
    let adjust = |counter, add| Action::AdjustTargetCounter {
        target: object,
        counter,
        add,
    };
    for state in [&mut game, &mut prohibited] {
        act(state, Action::Pass);
        act(state, Action::Pass);
    }
    reject(&mut prohibited, adjust(CounterKind::PlusOne, true));
    for kind in [CounterKind::PlusOne, CounterKind::Stun, CounterKind::Charge] {
        act(&mut prohibited, adjust(kind, false));
    }
    settle(&mut prohibited);
    assert_eq!(prohibited.counter_count(target, CounterKind::Charge), 1);

    reject(&mut game, adjust(CounterKind::Charge, true));
    act(&mut game, adjust(CounterKind::PlusOne, true));
    let before = game.snapshot();
    let revision = game.revision();
    let mut indexed = game.clone();
    for (kind, add) in [(CounterKind::Stun, false), (CounterKind::Charge, true)] {
        let action = adjust(kind, add);
        let index = indexed
            .legal_actions()
            .iter()
            .position(|a| a == &action)
            .unwrap();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut game, action);
        assert_eq!(game.snapshot(), indexed.snapshot());
    }
    settle(&mut game);
    assert_eq!(game.counter_count(target, CounterKind::PlusOne), 2);
    assert_eq!(game.counter_count(target, CounterKind::Stun), 0);
    assert_eq!(game.counter_count(target, CounterKind::Charge), 3);
    indexed.restore(&before).unwrap();
    assert_eq!(
        indexed.apply_index(player, revision, 0),
        Err(Error::StaleRevision)
    );
    assert_eq!(indexed.counter_count(target, CounterKind::PlusOne), 1);
}
