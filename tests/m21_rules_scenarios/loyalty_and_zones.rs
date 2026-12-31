use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const TARGET_CONTROLLER_ENTRANT: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::all_targets(TargetMove::Exile),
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

const INSTANT_PHASE_WALKER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SourceLoyaltyAtInstantSpeed],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            loyalty: Some(-3),
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::PhaseOut(Subject::Targets)],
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
fn instant_loyalty_phasing_preserves_the_attacking_connivers_last_known_facts() {
    fn activate(game: &mut Game, card: CardId, target: CardId) {
        act(
            game,
            Action::AnnounceActivate {
                card,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        act(
            game,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(game, Action::FinishTargets);
        }
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(game);
        }
    }

    let walker = Card::from_name("The Eternal Wanderer").unwrap();
    let _rules = fixture_rules::activate(&[(walker, &INSTANT_PHASE_WALKER)]);
    let attacker = Player::P0;
    let defender = attacker.other();
    let mut game = scenario(attacker);
    let bear = put(&mut game, attacker, "Bear Cub", Zone::Battlefield);
    put(
        &mut game,
        attacker,
        "Swordsman, Sharp Scoundrel",
        Zone::Battlefield,
    );
    let equipment = put(&mut game, attacker, "Goldvein Pick", Zone::Battlefield);
    let source = spawn(&mut game, defender, walker, Zone::Battlefield);
    game.add_counter(source, CounterKind::Loyalty, 4);
    let drawn = put(&mut game, attacker, "Hill Giant", Zone::Library);
    let bear_ref = game.object_ref(bear);
    activate(&mut game, equipment, bear);
    settle(&mut game);

    for _ in 0..4 {
        if game.state.pending == Pending::Attackers {
            break;
        }
        act(&mut game, Action::Pass);
    }
    act(&mut game, Action::Attack { card: bear });
    act(&mut game, Action::FinishAttackers);
    assert_eq!(game.state.stack.len(), 1);
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(defender));
    activate(&mut game, source, bear);
    assert_eq!(game.state.stack.len(), 2);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.object_view(bear).zone, Zone::PhasedOut);
    assert_eq!(game.object_ref(bear), bear_ref);
    assert_eq!(game.counter_count(source, CounterKind::Loyalty), 1);

    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(attacker));
    assert_eq!(game.object_view(drawn).zone, Zone::Hand);
    assert!(
        game.observe(defender)
            .objects
            .iter()
            .all(|object| object.id != drawn)
    );
    let before_discard = game.snapshot();
    let discard = Action::Discard { card: drawn };
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == discard)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(attacker, game.revision(), index)
        .unwrap();
    act(&mut game, discard);
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&before_discard).unwrap();
    assert_eq!(indexed.snapshot(), before_discard);
    assert_eq!(game.object_view(drawn).zone, Zone::Graveyard);
    assert_eq!(game.counter_count(bear, CounterKind::PlusOne), 0);
}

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
    while let Some(&id) = game.state.players[opponent.index()].library.first() {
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
            game.observe(viewer).known_library_top[opponent.index()]
                .map(|top| (top.object, top.card)),
            Some((
                if viewer == opponent {
                    game.object_ref(island)
                } else {
                    RevealedLibraryCard::FACE_ONLY
                },
                Card::Island
            ))
        );
    }
    let resolved = game.snapshot();
    game.restore(&before).unwrap();
    settle(&mut game);
    assert_eq!(game.snapshot(), resolved);
}

#[test]
fn opponent_reveals_and_shuffles_for_first_card_even_if_exile_is_prevented() {
    const REINCARNATE: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::OPPOSING_CREATURE),
            &[
                Instruction::EXILE,
                Instruction::DeployFirstCreatureFromTargetControllersLibrary,
            ],
        ),
        ..CardRules::EMPTY
    };

    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &REINCARNATE)]);
    let caster = Player::P0;
    let opponent = caster.other();
    let mut game = scenario(caster);
    let bear = put(&mut game, caster, "Bear Cub", Zone::Battlefield);
    let target = game.object_ref(bear);
    game.change_controller(target, opponent);
    let own_top = put(&mut game, caster, "Bear Cub", Zone::Library);
    let entrant = put(&mut game, opponent, "Hill Giant", Zone::Library);
    let card = spawn(&mut game, caster, spell, Zone::Hand);
    cast(&mut game, card, Some(Target::Card(bear)));

    let seed = game.state.rng.0;
    let pending = game.snapshot();
    let mut illegal = game.clone();
    illegal.change_controller(target, caster);
    settle(&mut illegal);
    assert_eq!(illegal.state.rng.0, seed);
    assert_eq!(illegal.object_view(entrant).zone, Zone::Library);
    assert!(illegal.observe(opponent).zone_reveals.is_empty());

    with_prevented_zone_move(target, || settle(&mut game));
    assert_eq!(game.object_ref(bear), target);
    assert_eq!(game.object_view(bear).controller, opponent);
    assert_ne!(game.state.rng.0, seed);
    assert_eq!(game.object_view(entrant).zone, Zone::Battlefield);
    assert_eq!(game.object_view(entrant).controller, opponent);
    assert_eq!(
        game.state.players[caster.index()].library.last(),
        Some(&own_top)
    );
    for player in [caster, opponent] {
        let observed = game.observe(player);
        let revealed: Vec<_> = observed
            .zone_reveals
            .iter()
            .filter(|event| event.owner == opponent && event.from == Zone::Library)
            .map(|event| event.card)
            .collect();
        assert_eq!(revealed, [Card::from_name("Hill Giant").unwrap()]);
        assert!(observed.known_library_top[opponent.index()].is_none());
    }
    let finished = game.snapshot();
    game.restore(&pending).unwrap();
    with_prevented_zone_move(target, || settle(&mut game));
    assert_eq!(game.snapshot(), finished);
}
