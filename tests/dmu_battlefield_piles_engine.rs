use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

mod support;
use support::*;

const PARTITION: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: true,
        cost: ActivationCost {
            loyalty: Some(-6),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: false,
        })),
        program: &[Instruction::PartitionTargetPlayersPermanents],
    }],
    ..CardRules::EMPTY
};
const OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureDies {
            relation: CastRelation::You,
            other: true,
            nontoken: false,
            subtype: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};
const HEXPROOF: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::PlayerHexproofThisTurn]),
    ..CardRules::EMPTY
};

fn walker_card() -> Card {
    Card::from_name("Ajani, Caller of the Pride").unwrap()
}

fn walker(game: &mut Game, controller: Player, loyalty: u64) -> CardId {
    let source = spawn(game, controller, walker_card(), Zone::Battlefield);
    game.add_counter(source, CounterKind::Loyalty, loyalty);
    source
}

fn activate(game: &mut Game, source: CardId, target: Player) {
    act(
        game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        game,
        Action::ChooseTarget {
            target: Target::Player(target),
        },
    );
    if matches!(game.state.pending, Pending::Targets { .. }) {
        act(game, Action::FinishTargets);
    }
    pay(game);
}

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn assign(object: ObjectRef, pile: BattlefieldPile) -> Action {
    Action::AssignBattlefieldPile { object, pile }
}

fn choose_pile(pile: BattlefieldPile) -> Action {
    Action::ChooseBattlefieldPile { pile }
}

#[test]
fn controller_partitions_the_exact_public_cohort_then_target_sacrifices_one_batch() {
    let observer_card = Card::from_name("Bear Cub").unwrap();
    let _rules =
        fixture_rules::activate(&[(walker_card(), &PARTITION), (observer_card, &OBSERVER)]);
    for controller in [Player::P0, Player::P1] {
        let target = controller.other();
        let mut game = scenario(controller);
        let source = walker(&mut game, controller, 6);
        let outside = put(&mut game, controller, "Forest", Zone::Battlefield);
        let observer = spawn(&mut game, target, observer_card, Zone::Battlefield);
        let victim = put(&mut game, controller, "Grizzly Bears", Zone::Battlefield);
        game.change_controller(game.object_ref(victim), target);
        let land = put(&mut game, target, "Forest", Zone::Battlefield);
        let phased = put(&mut game, target, "Candy Trail", Zone::Battlefield);
        game.phase_out_batch(&[phased]);

        activate(&mut game, source, target);
        passes(&mut game);
        assert_eq!(game.object_view(source).zone, Zone::Graveyard);
        assert_eq!(game.actor(), Some(controller));
        let [observer_ref, victim_ref, land_ref] =
            [observer, victim, land].map(|id| game.object_ref(id));
        let initial = game.observe(target).battlefield_piles.unwrap();
        assert_eq!((initial.controller, initial.target), (controller, target));
        assert_eq!(initial.remaining, [observer_ref, victim_ref, land_ref]);
        assert!(!initial.choosing);
        assert_eq!(game.observe(controller).battlefield_piles, Some(initial));
        assert!(game.observe(controller).library_piles.is_none());
        assert!(game.observe(target).library_piles.is_none());
        let checkpoint = game.snapshot();
        let first = assign(observer_ref, BattlefieldPile::First);
        assert_eq!(game.apply(target, first.clone()), Err(Error::WrongActor));
        assert_eq!(game.snapshot(), checkpoint);
        let wrong = assign(game.object_ref(outside), BattlefieldPile::First);
        reject(&mut game, wrong);
        reject(&mut game, choose_pile(BattlefieldPile::First));

        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == first)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(controller, indexed.revision(), index)
            .unwrap();
        act(&mut game, first.clone());
        assert_eq!(game.snapshot(), indexed.snapshot());
        reject(&mut game, first);
        act(&mut game, assign(victim_ref, BattlefieldPile::First));
        act(&mut game, assign(land_ref, BattlefieldPile::Second));

        assert_eq!(game.actor(), Some(target));
        let offered = game.observe(controller).battlefield_piles.unwrap();
        assert!(offered.remaining.is_empty());
        assert!(offered.choosing);
        assert_eq!(
            offered.piles,
            [vec![observer_ref, victim_ref], vec![land_ref]]
        );
        assert_eq!(game.observe(target).battlefield_piles, Some(offered));
        let pending = game.snapshot();
        let answer = choose_pile(BattlefieldPile::First);
        assert_eq!(
            game.apply(controller, answer.clone()),
            Err(Error::WrongActor)
        );
        assert_eq!(game.snapshot(), pending);

        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == answer)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(target, indexed.revision(), index)
            .unwrap();
        act(&mut game, answer);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(game.object_view(observer).zone, Zone::Graveyard);
        assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
        assert_eq!(game.object_view(victim).owner, controller);
        assert!(game.on_battlefield(land));
        assert!(game.on_battlefield(outside));
        assert_eq!(game.object_view(phased).zone, Zone::PhasedOut);
        assert!(game.observe(target).battlefield_piles.is_none());
        settle(&mut game);
        assert_eq!(game.state.players[target.index()].life, 21);

        game.restore(&pending).unwrap();
        act(&mut game, choose_pile(BattlefieldPile::Second));
        assert_eq!(game.object_view(land).zone, Zone::Graveyard);
        assert!(game.on_battlefield(observer) && game.on_battlefield(victim));
        assert_eq!(game.state.players[target.index()].life, 20);
    }
}

#[test]
fn self_targeting_and_empty_piles_preserve_both_choices() {
    let _rules = fixture_rules::activate(&[(walker_card(), &PARTITION)]);
    let controller = Player::P1;
    let mut game = scenario(controller);
    let source = walker(&mut game, controller, 7);
    let land = put(&mut game, controller, "Forest", Zone::Battlefield);
    activate(&mut game, source, controller);
    passes(&mut game);
    for id in [source, land] {
        let action = assign(game.object_ref(id), BattlefieldPile::Second);
        act(&mut game, action);
    }
    assert_eq!(game.actor(), Some(controller));
    let pending = game.snapshot();
    act(&mut game, choose_pile(BattlefieldPile::First));
    assert!(game.on_battlefield(source) && game.on_battlefield(land));
    game.restore(&pending).unwrap();
    act(&mut game, choose_pile(BattlefieldPile::Second));
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);

    let opponent = controller.other();
    let mut empty = scenario(controller);
    let source = walker(&mut empty, controller, 6);
    activate(&mut empty, source, opponent);
    passes(&mut empty);
    assert_eq!(empty.actor(), Some(opponent));
    let view = empty.observe(controller).battlefield_piles.unwrap();
    assert!(view.choosing && view.remaining.is_empty() && view.piles.iter().all(Vec::is_empty));
    let mut alternative = empty.clone();
    act(&mut empty, choose_pile(BattlefieldPile::First));
    act(&mut alternative, choose_pile(BattlefieldPile::Second));
    assert_eq!(empty.snapshot(), alternative.snapshot());
    assert_eq!(empty.state.pending, Pending::Priority);
}

#[test]
fn a_player_who_becomes_an_illegal_target_does_not_get_a_partition() {
    let _rules = fixture_rules::activate(&[
        (walker_card(), &PARTITION),
        (Card::from_name("Opt").unwrap(), &HEXPROOF),
    ]);
    let controller = Player::P0;
    let target = controller.other();
    let mut game = scenario(controller);
    let source = walker(&mut game, controller, 7);
    let land = put(&mut game, target, "Forest", Zone::Battlefield);
    let grant = put(&mut game, target, "Opt", Zone::Hand);
    activate(&mut game, source, target);
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(target));
    cast(&mut game, grant, None);
    settle(&mut game);
    assert!(game.observe(controller).battlefield_piles.is_none());
    assert!(game.on_battlefield(land));
    assert_eq!(game.counter_count(source, CounterKind::Loyalty), 1);
}
