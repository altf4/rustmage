use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::engine::funding::{FundingGoal, FundingState};
use rustmage_core::{cards::*, engine::*};

const THRESHOLD_LAND: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::IfOtherLandsAtLeast(2),
    ..CardRules::EMPTY
};

#[test]
fn land_entry_threshold_counts_only_other_controlled_lands_before_the_batch() {
    let _rules = fixture_rules::activate(&[(Card::Plains, &THRESHOLD_LAND)]);
    for player in [Player::P0, Player::P1] {
        for count in [1, 2, 3] {
            let mut game = scenario(player);
            for _ in 0..count {
                put(&mut game, player, "Swamp", Zone::Battlefield);
            }
            put(&mut game, player.other(), "Island", Zone::Battlefield);
            let land = put(&mut game, player, "Plains", Zone::Hand);
            let movement = game.entry_move(land, Zone::Battlefield, false);
            let goal = FundingGoal {
                actor: player,
                required: [0; 6],
                generic: 0,
                reserve: None,
                source: None,
            };
            let funding = FundingState::from_game(&game, &goal);
            assert_eq!(funding.entry_tapped(&movement), count >= 2);
            act(&mut game, Action::PlayLand { card: land });
            assert_eq!(game.object_view(land).tapped, count >= 2);
        }
    }

    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Swamp", Zone::Battlefield);
    let lands = [
        put(&mut game, player, "Plains", Zone::Graveyard),
        put(&mut game, player, "Plains", Zone::Graveyard),
    ];
    let moves = lands.map(|id| game.entry_move(id, Zone::Battlefield, false));
    game.stage_entries(moves.into(), None);
    for id in lands {
        assert!(game.on_battlefield(id));
        assert!(!game.object_view(id).tapped);
    }
}

const BASIC_LAND_THRESHOLD: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessControlsBasicLands(2),
    ..CardRules::EMPTY
};

#[test]
fn land_entry_threshold_counts_only_existing_basic_lands_under_its_controller() {
    let dual = Card::from_name("Glacial Fortress").unwrap();
    let _rules = fixture_rules::activate(&[(dual, &BASIC_LAND_THRESHOLD)]);
    for player in [Player::P0, Player::P1] {
        for basics in [1, 2] {
            let mut game = scenario(player);
            for _ in 0..basics {
                put(&mut game, player, "Swamp", Zone::Battlefield);
            }
            put(&mut game, player, "Temple Garden", Zone::Battlefield);
            put(&mut game, player.other(), "Forest", Zone::Battlefield);
            put(&mut game, player, "Forest", Zone::Graveyard);
            let land = spawn(&mut game, player, dual, Zone::Hand);
            let movement = game.entry_move(land, Zone::Battlefield, false);
            let goal = FundingGoal {
                actor: player,
                required: [0; 6],
                generic: 0,
                reserve: None,
                source: None,
            };
            let funding = FundingState::from_game(&game, &goal);
            assert_eq!(funding.entry_tapped(&movement), basics < 2);
            act(&mut game, Action::PlayLand { card: land });
            assert_eq!(game.object_view(land).tapped, basics < 2);
        }
    }

    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Swamp", Zone::Battlefield);
    let untapped_basic = put(&mut game, player, "Island", Zone::Graveyard);
    let dual = spawn(&mut game, player, dual, Zone::Graveyard);
    let moves = [untapped_basic, dual].map(|id| game.entry_move(id, Zone::Battlefield, false));
    game.stage_entries(moves.into(), None);
    assert!(game.on_battlefield(untapped_basic));
    assert!(!game.object_view(untapped_basic).tapped);
    assert!(game.on_battlefield(dual));
    assert!(game.object_view(dual).tapped);
}

const DOUBLE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::YOUR_CREATURE)),
        &[Instruction::double_stats(Subject::Targets)],
    ),
    ..CardRules::EMPTY
};

#[test]
fn doubling_power_and_toughness_uses_the_signed_resolving_pair_until_cleanup() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &DOUBLE)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let bearer = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(bearer)));
    game.state.objects[bearer as usize].growth = Stats {
        power: -3,
        toughness: 2,
    };
    settle(&mut game);
    assert_eq!(stats(&game, bearer), (-2, 8));
    let again = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, again, Some(Target::Card(bearer)));
    settle(&mut game);
    assert_eq!(stats(&game, bearer), (-4, 16));
    game.finish_cleanup();
    assert_eq!(stats(&game, bearer), (2, 2));
}

const BLOCKER: CardRules = CardRules {
    effect: Effect::Creature(5, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::BlocksEachCombat],
    }],
    ..CardRules::EMPTY
};

const MENACE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::MENACE,
    ..CardRules::EMPTY
};

const STRIP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::YOUR_CREATURE)),
        &[Instruction::RemoveTargetAbilitiesUntilEndOfTurn],
    ),
    ..CardRules::EMPTY
};

#[test]
fn intrinsic_block_requirement_respects_evasion_and_ability_loss() {
    let bear = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &BLOCKER),
        (bear, &MENACE),
        (Card::Shock, &STRIP),
    ]);
    let active = Player::P0;
    let defending = active.other();
    for (companion, suppressed) in [(false, false), (true, false), (true, true)] {
        let mut game = scenario(active);
        let attacker = put(&mut game, active, "Bear Cub", Zone::Battlefield);
        let golem = put(&mut game, defending, "Grizzly Bears", Zone::Battlefield);
        let other = companion.then(|| put(&mut game, defending, "Hill Giant", Zone::Battlefield));
        if suppressed {
            game.state.priority = defending;
            let spell = put(&mut game, defending, "Shock", Zone::Hand);
            cast(&mut game, spell, Some(Target::Card(golem)));
            settle(&mut game);
        }
        game.state.step = Step::Attackers;
        game.state.pending = Pending::Attackers;
        act(&mut game, Action::Attack { card: attacker });
        act(&mut game, Action::FinishAttackers);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        if let Some(other) = other.filter(|_| !suppressed) {
            reject(&mut game, Action::FinishBlockers);
            act(
                &mut game,
                Action::Block {
                    blocker: golem,
                    attacker,
                },
            );
            reject(&mut game, Action::FinishBlockers);
            act(
                &mut game,
                Action::Block {
                    blocker: other,
                    attacker,
                },
            );
        }
        act(&mut game, Action::FinishBlockers);
    }
}
