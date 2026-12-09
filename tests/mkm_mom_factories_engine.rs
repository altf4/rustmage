use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

#[test]
fn mom_token_factories_preserve_each_characteristic_and_factory_identity() {
    let cases = [
        (
            "elemental-blue-red",
            "Elemental",
            10,
            (1, 1),
            Keywords::NONE,
        ),
        ("first-mate-ragavan", "Monkey", 8, (2, 1), Keywords::NONE),
        ("knight-vigilance", "Knight", 3, (2, 2), Keywords::VIGILANCE),
        ("kraken-trample", "Kraken", 2, (1, 1), Keywords::TRAMPLE),
        ("hydra-lifelink", "Hydra", 17, (3, 3), Keywords::LIFELINK),
        ("hydra-reach", "Hydra", 17, (3, 3), Keywords::REACH),
        (
            "phyrexian-saproling",
            "Phyrexian",
            16,
            (1, 1),
            Keywords::NONE,
        ),
        ("soldier-lifelink", "Soldier", 1, (1, 1), Keywords::LIFELINK),
    ];
    let p = Player::P0;
    let mut game = scenario(p);
    for (name, subtype, colors, size, keywords) in cases {
        let factory = named(&format!("@token/mom-{name}"));
        game.create_tokens(p, factory, 1, false);
        let id = game
            .controlled_token_ids(p)
            .find(|&id| game.object_view(id).card == factory)
            .unwrap();
        let view = game.object_view(id);
        assert!(view.has_subtype(subtype));
        assert_eq!(view.colors, colors);
        assert_eq!(stats(&game, id), size);
        assert_eq!(game.keywords(id), keywords);
        if name == "first-mate-ragavan" {
            assert_eq!(view.name, "First Mate Ragavan");
            assert!(view.has_subtype("Pirate") && view.is_legendary());
        }
    }
}

#[test]
fn mom_emblems_register_their_owned_graveyard_and_ward_effects() {
    let p = Player::P0;
    let mut game = scenario(p);
    let land = put(&mut game, p, "Forest", Zone::Graveyard);
    reject(&mut game, Action::PlayLand { card: land });
    game.create_emblem(p, named("@emblem/mom-wrenn-realmbreaker"));
    act(&mut game, Action::PlayLand { card: land });
    assert!(game.on_battlefield(land));

    let knight = put(&mut game, p, "Knight of Malice", Zone::Battlefield);
    game.create_emblem(p, named("@emblem/mom-teferi-akosa"));
    assert_eq!(stats(&game, knight), (3, 2));
    act(&mut game, Action::Pass);
    let removal = put(&mut game, p.other(), "Murder", Zone::Hand);
    cast(&mut game, removal, Some(Target::Card(knight)));
    assert_eq!(game.state.stack.len(), 2);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(&mut game, Action::DeclineResolutionMana);
    settle(&mut game);
    assert!(game.on_battlefield(knight));
    assert_eq!(game.object_view(removal).zone, Zone::Graveyard);
}

const ANIMATION_KEYWORDS: Keywords = Keywords::VIGILANCE
    .union(Keywords::HEXPROOF)
    .union(Keywords::HASTE);
const ANIMATION: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 2,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            min: 0,
            max: 1,
        }),
        &[Instruction::AnimateTargetsUntilNextTurn {
            creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
            base: (3, 3),
            keywords: ANIMATION_KEYWORDS,
        }],
    ),
    ..CardRules::EMPTY
};

fn advance_turn(game: &mut Game) {
    game.state.step = Step::End;
    game.give_priority();
    act(game, Action::Pass);
    act(game, Action::Pass);
    assert_eq!(game.state.step, Step::Upkeep);
}

fn assert_land_animation(game: &Game, land: CardId, animated: bool) {
    let view = game.object_view(land);
    assert!(view.kinds & 2 != 0 && view.has_subtype("Forest"));
    assert_eq!(view.is_creature(), animated);
    assert_eq!(view.has_subtype("Elemental"), animated);
    assert_eq!(view.keywords.contains(ANIMATION_KEYWORDS), animated);
    if animated {
        assert_eq!(stats(game, land), (4, 4));
    }
}

#[test]
fn land_animation_expires_at_the_resolving_players_next_actual_turn() {
    let _rules = fixture_rules::activate(&[(named("Opt"), &ANIMATION)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let opponent = player.other();
        let land = put(&mut game, player, "Forest", Zone::Battlefield);
        let spell = put(&mut game, player, "Opt", Zone::Hand);
        let land_ref = game.object_ref(land);
        game.add_counter(land, CounterKind::PlusOne, 1);
        cast(&mut game, spell, Some(Target::Card(land)));
        settle(&mut game);
        assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
        assert_land_animation(&game, land, true);

        let checkpoint = game.snapshot();
        let mut extra_own_turn = game.clone();
        extra_own_turn.add_extra_turn(player, false);
        advance_turn(&mut extra_own_turn);
        assert_eq!(extra_own_turn.state.active, player);
        assert_land_animation(&extra_own_turn, land, false);

        game.record_control(land_ref, opponent, None);
        game.add_extra_turn(opponent, false);
        for _ in 0..2 {
            advance_turn(&mut game);
            assert_eq!(game.state.active, opponent);
            assert_eq!(game.object_view(land).controller, opponent);
            assert_land_animation(&game, land, true);
        }
        advance_turn(&mut game);
        assert_eq!(game.state.active, player);
        assert_land_animation(&game, land, false);

        extra_own_turn.restore(&checkpoint).unwrap();
        extra_own_turn.move_object(land, Zone::Exile);
        extra_own_turn.move_object(land, Zone::Battlefield);
        assert_ne!(extra_own_turn.object_ref(land), land_ref);
        assert_land_animation(&extra_own_turn, land, false);
    }
}

const MILL_PERMANENT: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(3)),
            Instruction::SelectMilled(MilledSelectionSpec {
                filter: MilledFilter::Permanent,
                count: MilledCount::Range {
                    minimum: 0,
                    maximum: 1,
                },
                destination: MilledDestination::Hand,
            }),
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn optional_permanent_recovery_includes_an_exact_milled_battle() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &MILL_PERMANENT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let old_battle = put(&mut game, player, "@fixture/siege-front", Zone::Graveyard);
    let battle = put(&mut game, player, "@fixture/siege-front", Zone::Library);
    let spell = put(&mut game, player, "Shock", Zone::Library);
    let land = put(&mut game, player, "Forest", Zone::Library);
    let source = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    cast(&mut game, source, None);
    for _ in 0..4 {
        act(&mut game, Action::Pass);
    }
    let battle = game.object_ref(battle);
    assert_eq!(
        game.observe(player).milled_choice.unwrap().candidates,
        [game.object_ref(land), battle]
    );
    for invalid in [old_battle, spell] {
        let object = game.object_ref(invalid);
        reject(&mut game, Action::SelectMilled { object });
    }
    let mut decline = game.clone();
    act(&mut decline, Action::FinishMilledSelection);
    assert_eq!(decline.object_view(battle.card).zone, Zone::Graveyard);
    act(&mut game, Action::SelectMilled { object: battle });
    assert_eq!(game.object_view(battle.card).zone, Zone::Hand);
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
}
