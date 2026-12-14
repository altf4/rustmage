use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const TARGET_CONTROLLER_ENTRANT: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::ExileAllTargets,
            Instruction::DeployFirstCreatureFromTargetControllersLibrary,
        ],
    ),
    ..CardRules::EMPTY
};

const COLORED_EXILE_WALKER: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            loyalty: Some(0),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::SourceCounterCost {
                kind: CounterKind::Loyalty,
            },
            Instruction::ExileColoredPermanentsAtMost(AmountValue::ChosenX),
        ],
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        sorcery: true,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn revealing_through_a_creature_uses_the_exiled_creatures_controller() {
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &TARGET_CONTROLLER_ENTRANT)]);
    let caster = Player::P0;
    let opponent = caster.other();
    let mut game = scenario(caster);
    let target = put(&mut game, caster, "Bear Cub", Zone::Battlefield);
    game.change_controller(game.object_ref(target), opponent);
    assert_eq!(game.object_view(target).controller, opponent);
    let caster_top = put(&mut game, caster, "Bear Cub", Zone::Library);
    let below_entrant = put(&mut game, opponent, "Bear Cub", Zone::Library);
    let entrant = put(&mut game, opponent, "Hill Giant", Zone::Library);
    let revealed_land = put(&mut game, opponent, "Plains", Zone::Library);
    let card = spawn(&mut game, caster, spell, Zone::Hand);
    cast(&mut game, card, Some(Target::Card(target)));
    let waiting = game.snapshot();
    let mut invalidated = game.clone();
    invalidated.move_object(target, Zone::Graveyard);
    settle(&mut invalidated);
    assert_eq!(invalidated.object_view(entrant).zone, Zone::Library);
    assert_eq!(invalidated.object_view(revealed_land).zone, Zone::Library);

    settle(&mut game);
    assert_eq!(game.object_view(target).zone, Zone::Exile);
    assert_eq!(game.object_view(entrant).zone, Zone::Battlefield);
    assert_eq!(game.object_view(entrant).controller, opponent);
    for id in [caster_top, below_entrant, revealed_land] {
        assert_eq!(game.object_view(id).zone, Zone::Library);
    }
    assert_eq!(
        game.state.players[caster.index()].library.last(),
        Some(&caster_top)
    );
    let finished = game.snapshot();
    game.restore(&waiting).unwrap();
    settle(&mut game);
    assert_eq!(game.snapshot(), finished);
}

#[test]
fn variable_loyalty_exile_uses_live_colors_and_the_real_paid_amount() {
    let walker = Card::from_name("The Eternal Wanderer").unwrap();
    let _rules = fixture_rules::activate(&[(walker, &COLORED_EXILE_WALKER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, walker, Zone::Battlefield);
    game.add_counter(source, CounterKind::Loyalty, 3);
    let friendly = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let opposing = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let high_cost = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let colorless = put(&mut game, player.other(), "Gingerbrute", Zone::Battlefield);
    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    reject(&mut game, Action::ChooseSourceCounterAmount { amount: 4 });
    act(&mut game, Action::ChooseSourceCounterAmount { amount: 2 });
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::Loyalty), 1);
    for id in [friendly, opposing] {
        assert_eq!(game.object_view(id).zone, Zone::Exile);
    }
    for id in [source, high_cost, colorless, land] {
        assert_eq!(game.object_view(id).zone, Zone::Battlefield);
    }
}

#[test]
fn a_revealed_singleton_without_a_creature_remains_public_after_shuffling() {
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &TARGET_CONTROLLER_ENTRANT)]);
    let caster = Player::P0;
    let opponent = caster.other();
    let mut game = scenario(caster);
    for id in game.state.players[opponent.index()].library.to_vec() {
        game.move_object(id, Zone::Exile);
    }
    let island = put(&mut game, opponent, "Island", Zone::Library);
    let bear = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    assert_eq!(
        game.observe(caster).known_library_top[opponent.index()],
        None
    );
    let transmute = spawn(&mut game, caster, spell, Zone::Hand);
    cast(&mut game, transmute, Some(Target::Card(bear)));
    let before = game.snapshot();
    settle(&mut game);
    assert_eq!(game.object_view(bear).zone, Zone::Exile);
    assert_eq!(game.object_view(island).zone, Zone::Library);
    for viewer in [caster, opponent] {
        assert_eq!(
            game.observe(viewer).known_library_top[opponent.index()].map(|top| top.object),
            Some(game.object_ref(island))
        );
    }
    let resolved = game.snapshot();
    game.restore(&before).unwrap();
    settle(&mut game);
    assert_eq!(game.snapshot(), resolved);
}
