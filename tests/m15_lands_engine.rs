//! Layer-four provider dependencies, intrinsic mana and landwalk.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const ALL_BASIC: CardRules = CardRules {
    effect: Effect::Land,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::ControlledLandsAllBasicTypes],
    }],
    ..CardRules::EMPTY
};

const SET_TYPE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::your_permanent(LAND_KIND)),
        &[Instruction::SetFixedBasicLandTypeUntilCleanup(
            BasicLandType::Mountain,
        )],
    ),
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn intrinsic(game: &Game, card: CardId, kind: BasicLandType) -> Action {
    let mut production = [0; 6];
    production[kind.index()] = 1;
    Action::TapGrantedMana {
        card,
        grantor: game.object_ref(card),
        production,
    }
}

#[test]
fn a_local_land_setter_suppresses_the_providers_other_land_grants_until_cleanup() {
    let _rules = fixture_rules::activate(&[
        (named("Fabled Passage"), &ALL_BASIC),
        (named("Opt"), &SET_TYPE),
    ]);
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Fabled Passage", Zone::Battlefield);
    let forest = put(&mut game, p, "Forest", Zone::Battlefield);
    let spell = put(&mut game, p, "Opt", Zone::Hand);
    let blue = intrinsic(&game, forest, BasicLandType::Island);
    assert!(game.legal_actions().contains(&blue));
    cast(&mut game, spell, Some(Target::Card(source)));
    settle(&mut game);
    assert!(game.has_subtype(source, "Mountain"));
    assert!(!game.printed_abilities_available(source));
    assert!(!game.has_subtype(forest, "Island"));
    reject(&mut game, blue.clone());
    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    assert!(game.has_subtype(forest, "Island"));
    assert!(game.printed_abilities_available(source));
}

const SWAMPS: CardRules = CardRules {
    effect: Effect::Land,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::AllLandsGainBasicType(
            BasicLandType::Swamp,
        )],
    }],
    ..CardRules::EMPTY
};

const ISLANDS: CardRules = CardRules {
    effect: Effect::Creature(8, 8),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::AllLandsGainBasicType(
            BasicLandType::Island,
        )],
    }],
    ..CardRules::EMPTY
};

const WATCH_SWAMPS: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Enters {
            relation: CastRelation::You,
            other: false,
            predicate: EntryPredicate::Permanent {
                kinds: LAND_KIND,
                subtypes: &["Swamp"],
                tokens: None,
            },
        },
        &[Instruction::gain_life(1)],
    )],
    ..CardRules::EMPTY
};

#[test]
fn additive_types_apply_to_both_seats_on_entry_and_survive_later_ability_loss() {
    let _rules = fixture_rules::activate(&[
        (named("Fabled Passage"), &SWAMPS),
        (Card::HillGiant, &ISLANDS),
        (named("Mind Stone"), &WATCH_SWAMPS),
    ]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        put(&mut game, player, "Mind Stone", Zone::Battlefield);
        let passage = put(&mut game, player, "Fabled Passage", Zone::Hand);
        let other = put(
            &mut game,
            player.other(),
            "Hidden Courtyard",
            Zone::Battlefield,
        );
        let hidden = put(&mut game, player.other(), "Fabled Passage", Zone::Hand);
        let giant = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
        assert!(!game.has_subtype(passage, "Island"));
        act(&mut game, Action::PlayLand { card: passage });
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 21);
        assert!(!game.has_subtype(hidden, "Swamp"));
        assert!(game.has_subtype(other, "Cave"));
        assert!(game.printed_abilities_available(other));
        assert!(!game.object_view(passage).card.is_basic_land());
        assert!(!game.has_subtype(giant, "Island"));
        game.remove_abilities_exact(
            &[game.object_ref(giant)],
            game.object_ref(passage),
            player,
            AnimationDuration::EndOfTurn,
        );
        assert!(!game.printed_abilities_available(giant));
        let late = put(&mut game, player, "Plains", Zone::Battlefield);
        for id in [passage, other, late] {
            let view = game.object_view(id);
            assert!(view.has_subtype("Island") && view.has_subtype("Swamp"));
        }
        assert!(game.has_subtype(late, "Plains"));
        let black = intrinsic(&game, late, BasicLandType::Swamp);
        let blue = intrinsic(&game, late, BasicLandType::Island);
        for action in [&black, &blue] {
            assert!(game.legal_actions().contains(action));
        }
        game.move_object(giant, Zone::Exile);
        reject(&mut game, blue);
        game.move_object(passage, Zone::Graveyard);
        reject(&mut game, black);
        for id in [passage, other, late] {
            assert!(!game.has_subtype(id, "Swamp") && !game.has_subtype(id, "Island"));
        }
    }
}

#[test]
fn a_type_setter_disables_the_granting_land_in_either_timestamp_order() {
    const SETTER: CardRules = CardRules {
        effect: Effect::Creature(2, 1),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Type,
            fragments: &[StaticAbilityFragment::NonbasicLandTypeWhileCounter {
                kind: BasicLandType::Mountain,
                counter: CounterKind::Conqueror,
            }],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (named("Fabled Passage"), &SWAMPS),
        (named("Goblin Piker"), &SETTER),
    ]);
    let p = Player::P0;
    for earlier in [true, false] {
        let mut game = scenario(p);
        let plain = put(&mut game, p, "Plains", Zone::Battlefield);
        let grant = |game: &mut Game| put(game, p.other(), "Fabled Passage", Zone::Battlefield);
        let source = earlier.then(|| grant(&mut game));
        let setter = put(&mut game, p, "Goblin Piker", Zone::Battlefield);
        game.add_counter(setter, CounterKind::Conqueror, 1);
        let source = source.unwrap_or_else(|| grant(&mut game));
        assert!(game.has_subtype(source, "Mountain"));
        assert!(!game.has_subtype(source, "Swamp"));
        assert!(!game.has_subtype(plain, "Swamp"));
        game.move_object(setter, Zone::Exile);
        assert!(game.has_subtype(source, "Swamp"));
        assert!(game.has_subtype(plain, "Swamp"));
    }
}

#[test]
fn added_land_types_fund_a_cast_and_an_old_mana_action_expires_with_the_provider() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &ISLANDS)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let land = put(&mut game, p, "Plains", Zone::Battlefield);
    let spell = put(&mut game, p, "Opt", Zone::Hand);
    game.state.players[p.index()].mana = [0; 6];
    let announce = Action::AnnounceCast { card: spell };
    reject(&mut game, announce.clone());
    let giant = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let tap = intrinsic(&game, land, BasicLandType::Island);
    let mut removed = game.clone();
    removed.move_object(giant, Zone::Graveyard);
    reject(&mut removed, tap.clone());
    reject(&mut removed, announce.clone());
    act(&mut game, announce);
    let saved = game.snapshot();
    let index = game.legal_actions().iter().position(|a| *a == tap).unwrap();
    let mut raw = game.clone();
    let mut indexed = game.clone();
    drop(game);
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    act(&mut raw, tap);
    for child in [&mut raw, &mut indexed] {
        assert_eq!(child.state.players[p.index()].mana, [0, 1, 0, 0, 0, 0]);
        pay(child);
        assert_eq!(child.object_view(spell).zone, Zone::Stack);
    }
    assert_eq!(indexed.snapshot(), raw.snapshot());
    indexed.restore(&saved).unwrap();
    assert_eq!(indexed.snapshot(), saved);
}

#[test]
fn repeated_global_type_grants_share_provider_work_for_the_entire_battlefield() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &ISLANDS)]);
    let p = Player::P0;
    for (sources, count) in [(40, 40), (171, 40), (40, 171), (171, 171)] {
        let mut game = scenario(p);
        for _ in 0..sources {
            spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
        }
        let lands: Vec<_> = (0..count)
            .map(|_| put(&mut game, p.other(), "Plains", Zone::Battlefield))
            .collect();
        for complete in [false, true] {
            Game::take_characteristic_provider_rows();
            Game::limit_next_legality_check(200 * game.state.objects.len());
            game.check_work(|| {
                ability_evaluation::during_visit(&game, || {
                    if complete {
                        ability_evaluation::evaluate_abilities(&game);
                    }
                    for &id in &lands {
                        assert!(game.has_subtype(id, "Island"));
                    }
                });
            })
            .expect("land grants must share the indexed timestamps");
            assert_eq!(Game::take_characteristic_provider_rows(), sources);
        }
        Game::take_characteristic_provider_rows();
        assert!(game.object_view(lands[0]).has_subtype("Island"));
        assert_eq!(Game::take_characteristic_provider_rows(), sources);
    }
}
