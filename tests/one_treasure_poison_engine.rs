use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const LOYALTY: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost::ZERO,
    cycling: false,
    exhaust: false,
    guard: ActivationGuard::Always,
    once_per_turn: false,
    origin: ActivationOrigin::Battlefield,
    program: &[],
    sorcery: true,
    targets: TargetPlan::NONE,
};
const WALKER: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-2),
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Creature),
            program: &[Instruction::MakeTargetsTreasure],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-9),
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Player {
                opponent_only: false,
            }),
            program: &[Instruction::PutPlayerCountersScaled {
                players: PlayerSet::Targeted,
                kind: PlayerCounterKind::Poison,
                amount: AmountValue::TargetPlayerCounterDeficit {
                    kind: PlayerCounterKind::Poison,
                    total: 9,
                },
            }],
            ..LOYALTY
        },
    ],
    extras: &CardExtras {
        starting_loyalty: 6,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const DOUBLE: ReplacementSpec = ReplacementSpec::PlayerCounters {
    kind: PlayerCounterKind::Poison,
    relation: CastRelation::Opponent,
    placed_by: None,
    effects_only: true,
    factor: 2,
    add: 0,
};
const DOUBLE_RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, DOUBLE)],
    }],
    extras: &CardExtras {
        replacement_effects: &[DOUBLE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn activate(game: &mut Game, source: CardId, ability: u16, target: Target) {
    act(
        game,
        Action::AnnounceActivate {
            card: source,
            ability,
            counter_payment: Counters::default(),
        },
    );
    act(game, Action::ChooseTarget { target });
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

#[test]
fn treasure_form_grants_mana_even_if_the_walker_leaves_before_resolution() {
    let walker = Card::from_name("Wrenn and Realmbreaker").unwrap();
    let _rules = fixture_rules::activate(&[(walker, &WALKER)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = spawn(&mut game, player, walker, Zone::Battlefield);
        game.add_counter(source, CounterKind::Loyalty, 6);
        let target = put(&mut game, player, "Serra Angel", Zone::Battlefield);
        game.add_counter(target, CounterKind::PlusOne, 1);
        let exact = game.object_ref(target);
        activate(&mut game, source, 0, Target::Card(target));
        game.move_object(source, Zone::Graveyard);
        settle(&mut game);
        assert_eq!(game.object_ref(target), exact);
        assert_eq!(game.object_view(target).kinds, 16);
        assert!(game.has_subtype(target, "Treasure"));
        assert!(!game.has_subtype(target, "Angel"));
        assert!(!game.keywords(target).contains(Keywords::FLYING));
        assert_eq!(game.counter_count(target, CounterKind::PlusOne), 1);

        let saved = game.snapshot();
        let spell = put(&mut game, player, "Savannah Lions", Zone::Hand);
        game.state.players[player.index()].mana = [0; 6];
        act(&mut game, Action::AnnounceCast { card: spell });
        act(
            &mut game,
            Action::TapGrantedMana {
                card: target,
                grantor: exact,
                production: [1, 0, 0, 0, 0, 0],
            },
        );
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(spell).zone, Zone::Battlefield);
        assert_eq!(game.object_view(target).zone, Zone::Graveyard);

        game.restore(&saved).unwrap();
        game.move_object(target, Zone::Exile);
        game.move_object(target, Zone::Battlefield);
        assert_ne!(game.object_ref(target), exact);
        assert_eq!(game.object_view(target).kinds, 1);
        assert!(game.keywords(target).contains(Keywords::FLYING));
    }
}

#[test]
fn targeted_counter_deficit_uses_live_totals_and_ordinary_replacement_rules() {
    let walker = Card::from_name("Wrenn and Realmbreaker").unwrap();
    let multiplier = Card::from_name("Candy Trail").unwrap();
    let _rules = fixture_rules::activate(&[(walker, &WALKER), (multiplier, &DOUBLE_RULES)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let opposing = player.other();
        let source = spawn(&mut game, player, walker, Zone::Battlefield);
        game.add_counter(source, CounterKind::Loyalty, 9);
        game.state.players[opposing.index()].poison_counters = 5;
        activate(&mut game, source, 1, Target::Player(opposing));
        assert_eq!(game.object_view(source).zone, Zone::Graveyard);
        let saved = game.snapshot();

        game.state.players[opposing.index()].poison_counters = 8;
        settle(&mut game);
        assert_eq!(
            game.observe(player).players[opposing.index()].poison_counters,
            9
        );
        assert!(game.outcome().is_none());

        game.restore(&saved).unwrap();
        spawn(&mut game, player, multiplier, Zone::Battlefield);
        game.state.players[opposing.index()].poison_counters = 8;
        settle(&mut game);
        assert_eq!(
            game.observe(player).players[opposing.index()].poison_counters,
            10
        );
        assert!(game.outcome().is_some());

        game.restore(&saved).unwrap();
        spawn(&mut game, player, multiplier, Zone::Battlefield);
        game.state.players[opposing.index()].poison_counters = 9;
        settle(&mut game);
        assert_eq!(
            game.observe(player).players[opposing.index()].poison_counters,
            9
        );
        assert!(game.outcome().is_none());
    }
}
