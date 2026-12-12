//! An exact target can gain or lose any kind of counter while the spell waits.

use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const GUARDED_KEYWORDS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[
            Instruction::IfLiveTarget {
                predicate: LiveTargetPredicate::HasCounters,
                skip: 1,
            },
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::FLYING,
            },
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn the_guard_checks_live_counters_of_every_kind_on_the_exact_target() {
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &GUARDED_KEYWORDS)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let target = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let spell = spawn(&mut game, player, spell, Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(target)));

    for kind in [CounterKind::PlusOne, CounterKind::Quest] {
        let mut added = game.clone();
        added.add_counter(target, kind, 1);
        settle(&mut added);
        assert!(added.keywords(target).contains(Keywords::FLYING));

        let mut reincarnated = game.clone();
        reincarnated.move_object(target, Zone::Exile);
        reincarnated.move_object(target, Zone::Battlefield);
        reincarnated.add_counter(target, kind, 1);
        settle(&mut reincarnated);
        assert!(!reincarnated.keywords(target).contains(Keywords::FLYING));
    }

    settle(&mut game);
    assert!(!game.keywords(target).contains(Keywords::FLYING));

    let spell = put(&mut game, player, "Opt", Zone::Hand);
    game.add_counter(target, CounterKind::Shield, 1);
    cast(&mut game, spell, Some(Target::Card(target)));
    game.remove_all_counters(target);
    settle(&mut game);
    assert!(!game.keywords(target).contains(Keywords::FLYING));
}
