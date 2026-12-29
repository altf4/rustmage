//! X-dependent creature selection and resolution for the two creature Finales.

use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const SOURCE: &str = "Red Sun's Twilight";
const DEVASTATION: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::SearchLibraryAndOrGraveyardToBattlefieldUpToX(SearchFilter::Creature),
            Instruction::IfAmountAtLeast {
                value: AmountValue::ChosenX,
                minimum: 10,
                skip: 1,
            },
            Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::YOUR_CREATURES,
                predicates: &[],
                effect: BattlefieldGroupEffect::Modify {
                    power: 1,
                    toughness: 1,
                    amount: AmountValue::ChosenX,
                    keywords: Keywords::HASTE,
                },
            },
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const ETERNITY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::ToughnessAtMostX {
                base: &TargetRule::CREATURE,
                x: None,
            },
            min: 0,
            max: 3,
        }),
        &[
            Instruction::all_targets(TargetMove::Destroy { regenerate: true }),
            Instruction::IfAmountAtLeast {
                value: AmountValue::ChosenX,
                minimum: 10,
                skip: 1,
            },
            Instruction::ReturnGraveyardCreatures {
                players: PlayerSet::Controller,
                maximum_mana_value: u64::MAX,
            },
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn announce_x(game: &mut Game, source: CardId, x: u32) {
    act(game, Action::AnnounceCast { card: source });
    act(game, Action::ChooseX { value: x });
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

#[test]
fn devastation_uses_declared_x_and_freezes_both_effects_after_the_selected_entry() {
    let _rules = fixture_rules::activate(&[(named(SOURCE), &DEVASTATION)]);
    for (player, x, library) in [(Player::P0, 9, false), (Player::P1, 12, true)] {
        let mut game = scenario(player);
        let found = put(
            &mut game,
            player,
            "Bear Cub",
            if library {
                Zone::Library
            } else {
                Zone::Graveyard
            },
        );
        let big = spawn(
            &mut game,
            player,
            named("Ghalta, Primal Hunger"),
            Zone::Graveyard,
        );
        let prior = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let opponent = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let late = put(&mut game, player, "Bear Cub", Zone::Hand);
        let spell = put(&mut game, player, SOURCE, Zone::Hand);
        announce_x(&mut game, spell, x);
        pay(&mut game);
        pass_pair(&mut game);
        let before = game.state.players[player.index()].library.clone();
        act(
            &mut game,
            Action::ChooseSearchZones {
                library,
                graveyard: true,
            },
        );
        assert_eq!(
            game.observe(player).zone_search.unwrap().maximum_mana_value,
            u64::from(x)
        );
        let choose_big = Action::ChooseSearch { card: big };
        assert_eq!(game.legal_actions().contains(&choose_big), x >= 12);
        if library {
            assert!(
                game.observe(player.other())
                    .zone_search
                    .unwrap()
                    .cards
                    .is_none()
            );
        }
        assert_eq!(stats(&game, prior), (2, 2));
        act(&mut game, Action::ChooseSearch { card: found });
        act(&mut game, Action::FinishSearch);
        assert_eq!(game.object_view(found).zone, Zone::Battlefield);
        assert!(game.object_view(found).summoning_sick);
        assert_eq!(game.counter_count(found, CounterKind::PlusOne), 0);
        let bonus = if x >= 10 { i128::from(x) } else { 0 };
        for creature in [found, prior] {
            assert_eq!(stats(&game, creature), (2 + bonus, 2 + bonus));
            assert_eq!(game.keywords(creature).contains(Keywords::HASTE), x >= 10);
        }
        assert_eq!(stats(&game, opponent), (2, 2));
        assert!(!game.keywords(opponent).contains(Keywords::HASTE));
        if !library {
            assert_eq!(game.state.players[player.index()].library, before);
        }
        game.state.players[player.index()].mana = [8; 6];
        cast(&mut game, late, None);
        settle(&mut game);
        assert_eq!(stats(&game, late), (2, 2));
        assert!(!game.keywords(late).contains(Keywords::HASTE));

        game.state.step = Step::End;
        pass_pair(&mut game);
        for creature in [found, prior] {
            assert_eq!(stats(&game, creature), (2, 2));
            assert!(!game.keywords(creature).contains(Keywords::HASTE));
        }
    }
}

#[test]
fn devastation_still_grows_and_grants_haste_after_a_library_search_finds_nothing() {
    let _rules = fixture_rules::activate(&[(named(SOURCE), &DEVASTATION)]);
    let controller = Player::P0;
    let mut game = scenario(controller);
    let bear = put(&mut game, controller, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut game, controller, SOURCE, Zone::Hand);
    announce_x(&mut game, spell, 10);
    pay(&mut game);
    pass_pair(&mut game);
    let library = game.state.players[controller.index()].library.clone();
    act(
        &mut game,
        Action::ChooseSearchZones {
            library: true,
            graveyard: false,
        },
    );
    let mut indexed = game.clone();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == Action::FinishSearch)
        .unwrap();
    indexed
        .apply_index(controller, game.revision(), index)
        .unwrap();
    act(&mut game, Action::FinishSearch);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_ne!(game.state.players[controller.index()].library, library);
    assert_eq!(stats(&game, bear), (12, 12));
    assert!(game.keywords(bear).contains(Keywords::HASTE));
}

#[test]
fn eternity_destroys_surviving_targets_then_returns_the_whole_own_creature_graveyard() {
    let _rules = fixture_rules::activate(&[(named(SOURCE), &ETERNITY)]);
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let spell = put(&mut game, player, SOURCE, Zone::Hand);
    let ten = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let nine = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let small = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let too_large = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let unused = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let growth = put(&mut game, opponent, "Giant Growth", Zone::Hand);
    let grave = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    let foreign = put(&mut game, opponent, "Bear Cub", Zone::Graveyard);
    let land = put(&mut game, player, "Forest", Zone::Graveyard);
    game.add_counter(ten, CounterKind::PlusOne, 8);
    game.add_counter(nine, CounterKind::PlusOne, 7);
    game.add_counter(too_large, CounterKind::PlusOne, 8);
    let ten_ref = game.object_ref(ten);
    announce_x(&mut game, spell, 10);
    reject(&mut game, target(too_large));
    act(&mut game, target(ten));
    reject(&mut game, target(ten));
    act(&mut game, target(nine));
    act(&mut game, target(small));
    reject(&mut game, target(unused));
    pay(&mut game);

    let mut lost_all = game.clone();
    for target in [ten, nine, small] {
        lost_all.move_object(target, Zone::Exile);
    }
    settle(&mut lost_all);
    assert_eq!(lost_all.object_view(grave).zone, Zone::Graveyard);

    act(&mut game, Action::Pass);
    cast(&mut game, growth, Some(Target::Card(nine)));
    settle(&mut game);
    assert_eq!(game.object_view(ten).zone, Zone::Battlefield);
    assert_ne!(game.object_ref(ten), ten_ref);
    assert_eq!(stats(&game, ten), (2, 2));
    assert_eq!(game.object_view(grave).zone, Zone::Battlefield);
    assert_eq!(stats(&game, nine), (12, 12));
    assert_eq!(game.object_view(small).zone, Zone::Graveyard);
    for card in [too_large, unused] {
        assert_eq!(game.object_view(card).zone, Zone::Battlefield);
    }
    for card in [foreign, land] {
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }
}

#[test]
fn eternity_binds_zero_and_can_resolve_with_no_targets_at_either_side_of_the_threshold() {
    let _rules = fixture_rules::activate(&[(named(SOURCE), &ETERNITY)]);
    let player = Player::P0;
    let mut root = scenario(player);
    let spell = put(&mut root, player, SOURCE, Zone::Hand);
    let bear = put(&mut root, player, "Bear Cub", Zone::Battlefield);
    let grave = put(&mut root, player, "Hill Giant", Zone::Graveyard);

    // An instruction casting a spell during resolution can reach a target
    // announcement after a toughness reduction and before the next SBA check.
    let mut negative = root.clone();
    act(&mut negative, Action::AnnounceCast { card: spell });
    negative.state.objects[bear as usize].growth.toughness -= 3;
    act(&mut negative, Action::ChooseX { value: 0 });
    assert_eq!(stats(&negative, bear), (2, -1));
    assert!(negative.legal_actions().contains(&target(bear)));

    let mut zero = root.clone();
    announce_x(&mut zero, spell, 0);
    assert_eq!(zero.state.pending, Pending::PayCosts { player });
    reject(&mut zero, target(bear));
    pay(&mut zero);
    settle(&mut zero);
    assert_eq!(zero.object_view(grave).zone, Zone::Graveyard);

    for x in [9, 10] {
        let mut game = root.clone();
        announce_x(&mut game, spell, x);
        assert!(game.legal_actions().contains(&target(bear)));
        act(&mut game, Action::FinishTargets);
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(bear).zone, Zone::Battlefield);
        assert_eq!(
            game.object_view(grave).zone,
            if x == 10 {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
    }
}
