//! Read both axes of a colorless creature's current or last known stats.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const ENTRANT_STATS: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::other_enters_you(EntryPredicate::ColorlessCreature),
        &[
            Instruction::may(1),
            Instruction::SetResolvedBaseStats {
                subject: Subject::Source,
                power: Some(ResolvedStatValue::EnteringPower),
                toughness: Some(ResolvedStatValue::EnteringToughness),
            },
        ],
    )],
    ..CardRules::EMPTY
};

#[test]
fn colorless_entrant_grants_both_live_or_departed_stats_to_the_exact_source() {
    let card = Card::from_name("Ornithopter").unwrap();
    let _scope = fixture_rules::activate(&[(card, &ENTRANT_STATS)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let source = spawn(&mut game, p, card, Zone::Hand);
    cast(&mut game, source, None);
    settle(&mut game);
    for name in ["Grizzly Bears", "Bone Saw"] {
        let ignored = put(&mut game, p, name, Zone::Hand);
        cast(&mut game, ignored, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert!(game.state.stack.is_empty());
    }
    let entrant = put(&mut game, p, "Hedron Crawler", Zone::Hand);
    cast(&mut game, entrant, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let original = game.object_ref(entrant);
    assert_eq!(
        game.state.stack.last().unwrap().entering_object,
        Some(original)
    );
    game.add_counter(source, CounterKind::PlusOne, 1);
    game.add_counter(entrant, CounterKind::PlusOne, 2);
    assert_eq!(stats(&game, entrant), (2, 3));
    let resolve = |game: &mut Game, accept| {
        act(game, Action::Pass);
        act(game, Action::Pass);
        act(game, Action::ChooseOptional { accept });
    };
    let mut live = game.clone();
    resolve(&mut live, true);
    assert_eq!(stats(&live, source), (3, 4));
    live.move_object(entrant, Zone::Exile);
    assert_eq!(stats(&live, source), (3, 4));

    let mut declined = game.clone();
    resolve(&mut declined, false);
    assert_eq!(stats(&declined, source), (2, 2));
    game.move_object(entrant, Zone::Exile);
    let before = game.snapshot();
    game.move_object(entrant, Zone::Battlefield);
    assert_ne!(game.object_ref(entrant), original);
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 2);
    resolve(&mut game, true);
    assert_eq!(stats(&game, source), (1, 2));
    resolve(&mut game, true);
    assert_eq!(stats(&game, source), (3, 4));
    game.restore(&before).unwrap();
    resolve(&mut game, true);
    assert_eq!(stats(&game, source), (3, 4));
}
