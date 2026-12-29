//! Shared loyalty costs and announcement-time allocation used by ONE planeswalkers.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const PLAYER_TARGET: TargetPlan = TargetPlan::Single(TargetSpec::one(TargetRule::PLAYER));
const ACTIVATE: ActivatedAbility = ActivatedAbility {
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
    sorcery: true,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
};
const MILL_DRAW: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost {
        loyalty: Some(-2),
        ..ActivationCost::ZERO
    },
    targets: PLAYER_TARGET,
    program: &[
        Instruction::mill(PlayerSet::Targeted, 3),
        Instruction::IfAmountAtLeast {
            value: AmountValue::Stat(StatValue::LargestGraveyard),
            minimum: 20,
            skip: 2,
        },
        Instruction::draw(3),
        Instruction::Skip(1),
        Instruction::draw(1),
    ],
    ..ACTIVATE
};
const MILL_X: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost {
        loyalty: Some(0),
        ..ActivationCost::ZERO
    },
    targets: PLAYER_TARGET,
    program: &[
        Instruction::SourceCounterCost {
            kind: CounterKind::Loyalty,
        },
        Instruction::Mill(
            PlayerSet::Targeted,
            MillAmount::Amount(AmountValue::Multiple {
                value: &AmountValue::ChosenX,
                factor: 3,
            }),
        ),
    ],
    ..ACTIVATE
};
const JACE: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[MILL_DRAW, MILL_X],
    ..CardRules::EMPTY
};

const DIVIDE: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            loyalty: Some(-4),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec {
            rule: TargetRule::permanent(1 | PLANESWALKER_KIND, TargetRelation::Any),
            min: 0,
            max: usize::MAX,
        }),
        program: &[Instruction::DamageDivided {
            total: AmountValue::GreatestCreaturePower(CreatureFilter::YOURS),
            remember_creatures: false,
        }],
        ..ACTIVATE
    }],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn walker(game: &mut Game, player: Player) -> CardId {
    let id = put(
        game,
        player,
        "Ajani, Caller of the Pride",
        Zone::Battlefield,
    );
    game.add_counter(id, CounterKind::Loyalty, 5);
    id
}

fn announce(game: &mut Game, id: CardId, index: u16) {
    act(
        game,
        Action::AnnounceActivate {
            card: id,
            ability: index,
            counter_payment: Counters::default(),
        },
    );
}

fn target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
}

fn finish_targets(game: &mut Game) {
    if matches!(game.state.pending, Pending::Targets { .. }) {
        act(game, Action::FinishTargets);
    }
}

fn graveyard_count(game: &Game, player: Player) -> usize {
    game.state
        .objects
        .iter()
        .filter(|card| card.owner == player && card.zone == Zone::Graveyard)
        .count()
}

#[test]
fn mill_checks_the_largest_graveyard_after_the_move_and_draws_only_once() {
    let _rules = fixture_rules::activate(&[(named("Ajani, Caller of the Pride"), &JACE)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        for (ours, theirs, draws) in [(12, 16, 1), (0, 17, 3), (20, 0, 3), (20, 17, 3)] {
            let mut game = scenario(player);
            let source = walker(&mut game, player);
            for (owner, amount) in [(player, ours), (opponent, theirs)] {
                for _ in 0..amount {
                    put(&mut game, owner, "Forest", Zone::Graveyard);
                }
            }
            announce(&mut game, source, 0);
            target(&mut game, Target::Player(opponent));
            finish_targets(&mut game);
            pay(&mut game);
            assert_eq!(game.counter_count(source, CounterKind::Loyalty), 3);
            settle(&mut game);
            assert_eq!(graveyard_count(&game, opponent), theirs + 3);
            assert_eq!(game.hand_count(player), draws, "{ours}/{theirs}");
        }
    }
}

#[test]
fn variable_loyalty_mill_accepts_zero_and_copies_the_paid_x_without_spending_loyalty_again() {
    let _rules = fixture_rules::activate(&[(named("Ajani, Caller of the Pride"), &JACE)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let walker = walker(&mut game, player);
    let camera = put(
        &mut game,
        player,
        "Peter Parker's Camera",
        Zone::Battlefield,
    );
    game.add_counter(camera, CounterKind::Film, 1);
    for _ in 0..6 {
        put(&mut game, opponent, "Forest", Zone::Library);
    }

    announce(&mut game, walker, 1);
    reject(&mut game, Action::ChooseSourceCounterAmount { amount: 6 });
    let mut zero = game.clone();
    act(&mut zero, Action::ChooseSourceCounterAmount { amount: 0 });
    target(&mut zero, Target::Player(opponent));
    finish_targets(&mut zero);
    pay(&mut zero);
    settle(&mut zero);
    assert_eq!(graveyard_count(&zero, opponent), 0);
    assert_eq!(zero.counter_count(walker, CounterKind::Loyalty), 5);

    act(&mut game, Action::ChooseSourceCounterAmount { amount: 2 });
    target(&mut game, Target::Player(opponent));
    finish_targets(&mut game);
    pay(&mut game);
    let original = game.state.stack.last().unwrap().id;
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 3);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: camera,
            ability: 0,
            counter_payment: Counters::of(CounterKind::Film, 1),
        },
    );
    target(&mut game, Target::Stack(original));
    finish_targets(&mut game);
    pay(&mut game);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    if game.legal_actions().contains(&Action::FinishStackTargets) {
        act(&mut game, Action::FinishStackTargets);
    }
    assert!(game.state.stack.last().unwrap().is_copy);
    assert_eq!(game.state.stack.last().unwrap().loyalty_x, Some(2));
    settle(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 3);
    assert_eq!(graveyard_count(&game, opponent), 12);
}

#[test]
fn divided_damage_can_omit_positive_x_targets_and_drops_only_an_illegal_share() {
    let _rules = fixture_rules::activate(&[(named("Ajani, Caller of the Pride"), &DIVIDE)]);
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let walker = walker(&mut game, player);
    let biggest = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let recipient = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let doomed_target = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let non_target = put(&mut game, opponent, "Prophetic Prism", Zone::Battlefield);
    announce(&mut game, walker, 0);
    assert_eq!(
        game.state
            .announcing
            .as_ref()
            .unwrap()
            .item
            .announced_division
            .as_deref(),
        Some(&3)
    );

    let mut omit = game.clone();
    act(&mut omit, Action::FinishTargets);
    pay(&mut omit);
    settle(&mut omit);
    assert_eq!(omit.counter_count(walker, CounterKind::Loyalty), 1);
    assert_eq!(omit.object_view(recipient).damage, 0);

    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(non_target),
        },
    );
    target(&mut game, Target::Card(recipient));
    target(&mut game, Target::Card(doomed_target));
    finish_targets(&mut game);
    reject(&mut game, Action::AllocateTargetAmount { amount: 0 });
    reject(&mut game, Action::AllocateTargetAmount { amount: 3 });
    act(&mut game, Action::AllocateTargetAmount { amount: 1 });
    act(&mut game, Action::AllocateTargetAmount { amount: 2 });
    pay(&mut game);
    game.move_object(biggest, Zone::Graveyard);
    game.move_object(doomed_target, Zone::Exile);
    game.move_object(doomed_target, Zone::Battlefield);
    settle(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 1);
    assert_eq!(game.object_view(recipient).damage, 1);
    assert_eq!(game.object_view(doomed_target).damage, 0);
}

const DAMAGE_TARGET: TargetPlan = TargetPlan::Single(TargetSpec::one(TargetRule::permanent(
    1 | PLANESWALKER_KIND,
    TargetRelation::Any,
)));
const EXILING_DAMAGE: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(0),
                ..ActivationCost::ZERO
            },
            targets: DAMAGE_TARGET,
            program: &[
                Instruction::SourceCounterCost {
                    kind: CounterKind::Loyalty,
                },
                Instruction::Damage {
                    amount: AmountValue::ChosenX,
                    mode: DamageMode::ExileIfDies(DamageExile::Permanents),
                },
            ],
            ..ACTIVATE
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(0),
                ..ActivationCost::ZERO
            },
            targets: DAMAGE_TARGET,
            program: &[Instruction::damage(1)],
            ..ACTIVATE
        },
    ],
    ..CardRules::EMPTY
};
const REDIRECT: ReplacementSpec = ReplacementSpec::RedirectControlledDamageToSource;
const REDIRECTOR: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, REDIRECT)],
    }],
    ..CardRules::EMPTY
};

fn commit_loyalty_damage(game: &mut Game, source: CardId, target_id: CardId, amount: u64) {
    announce(game, source, 0);
    act(game, Action::ChooseSourceCounterAmount { amount });
    target(game, Target::Card(target_id));
    finish_targets(game);
    pay(game);
}

fn destroy_damaged(game: &mut Game, player: Player, target_id: CardId) {
    let removal = put(game, player, "Murder", Zone::Hand);
    cast(game, removal, Some(Target::Card(target_id)));
    settle(game);
}

#[test]
fn loyalty_exiling_damage_marks_actual_positive_recipients_of_the_exact_packet() {
    let _rules = fixture_rules::activate(&[
        (named("Ajani, Caller of the Pride"), &EXILING_DAMAGE),
        (Card::HillGiant, &REDIRECTOR),
    ]);
    let player = Player::P1;
    let opponent = player.other();
    let mut root = scenario(player);
    let source = walker(&mut root, player);
    let victim = put(&mut root, opponent, "Gigantosaurus", Zone::Battlefield);

    for (amount, shield, destination) in [
        (0, false, Zone::Graveyard),
        (1, true, Zone::Graveyard),
        (1, false, Zone::Exile),
    ] {
        let mut game = root.clone();
        if shield {
            game.add_counter(victim, CounterKind::Shield, 1);
        }
        commit_loyalty_damage(&mut game, source, victim, amount);
        let old_source = game.object_ref(source);
        game.move_object(source, Zone::Exile);
        settle(&mut game);
        assert_eq!(
            game.object_view(victim).damage,
            if shield { 0 } else { i128::from(amount) }
        );
        if destination == Zone::Exile {
            let rules = game.state.death_exile_replacements.as_ref().unwrap();
            assert_eq!(rules[0].source, old_source);
            assert_eq!(rules[0].object, game.object_ref(victim));
        }
        destroy_damaged(&mut game, player, victim);
        assert_eq!(game.object_view(victim).zone, destination);
    }

    let mut ordinary = root.clone();
    announce(&mut ordinary, source, 1);
    target(&mut ordinary, Target::Card(victim));
    finish_targets(&mut ordinary);
    pay(&mut ordinary);
    settle(&mut ordinary);
    destroy_damaged(&mut ordinary, player, victim);
    assert_eq!(ordinary.object_view(victim).zone, Zone::Graveyard);

    let mut redirected = root.clone();
    let recipient = put(&mut redirected, opponent, "Hill Giant", Zone::Battlefield);
    commit_loyalty_damage(&mut redirected, source, victim, 1);
    settle(&mut redirected);
    assert_eq!(redirected.object_view(victim).damage, 0);
    assert_eq!(redirected.object_view(recipient).damage, 1);
    destroy_damaged(&mut redirected, player, victim);
    destroy_damaged(&mut redirected, player, recipient);
    assert_eq!(redirected.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(redirected.object_view(recipient).zone, Zone::Exile);

    let mut copied = root.clone();
    let second = put(&mut copied, opponent, "Bear Cub", Zone::Battlefield);
    let camera = put(
        &mut copied,
        player,
        "Peter Parker's Camera",
        Zone::Battlefield,
    );
    copied.add_counter(camera, CounterKind::Film, 1);
    commit_loyalty_damage(&mut copied, source, victim, 1);
    let original = copied.state.stack.last().unwrap().id;
    act(
        &mut copied,
        Action::AnnounceActivate {
            card: camera,
            ability: 0,
            counter_payment: Counters::of(CounterKind::Film, 1),
        },
    );
    target(&mut copied, Target::Stack(original));
    finish_targets(&mut copied);
    pay(&mut copied);
    act(&mut copied, Action::Pass);
    act(&mut copied, Action::Pass);
    act(
        &mut copied,
        Action::SetStackTarget {
            index: 0,
            target: Target::Card(second),
        },
    );
    act(&mut copied, Action::FinishStackTargets);
    settle(&mut copied);
    assert_eq!(copied.object_view(victim).damage, 1);
    assert_eq!(copied.object_view(second).damage, 1);
    assert_eq!(copied.counter_count(source, CounterKind::Loyalty), 4);
    destroy_damaged(&mut copied, player, second);
    assert_eq!(copied.object_view(second).zone, Zone::Exile);

    let walker = put(
        &mut root,
        opponent,
        "Jace, the Perfected Mind",
        Zone::Battlefield,
    );
    root.add_counter(walker, CounterKind::Loyalty, 1);
    commit_loyalty_damage(&mut root, source, walker, 1);
    settle(&mut root);
    assert_eq!(root.object_view(walker).zone, Zone::Exile);
}

const FOLLOWER: Card = Card::from_catalogue_id(5547);
const RED_WALKERS: BattlefieldFilter = BattlefieldFilter {
    kinds: 64,
    ..BattlefieldFilter::YOURS
};
const FOLLOWERS: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(0),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::Matching(&[RED_WALKERS]),
                predicates: &[TargetPredicate::Colors(8)],
                effect: BattlefieldGroupEffect::AddCounters {
                    kind: CounterKind::Loyalty,
                    amount: AmountValue::Fixed(1),
                    remember: false,
                },
            }],
            ..ACTIVATE
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(0),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::CreateTokensWithPermanentKeywordsThenCleanup {
                token: FOLLOWER,
                amount: AmountValue::Fixed(2),
                keywords: Keywords::HASTE,
                cleanup: temporary_tokens::TokenCleanup::NextEndStepSacrifice,
            }],
            ..ACTIVATE
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn reality_sculptor_sums_only_controlled_jaces_when_activating_zero_loyalty() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = put(
        &mut game,
        player,
        "Jace, Reality Sculptor",
        Zone::Battlefield,
    );
    let ally = put(
        &mut game,
        player,
        "Jace, Arcane Strategist",
        Zone::Battlefield,
    );
    let enemy = put(
        &mut game,
        opponent,
        "Jace, the Perfected Mind",
        Zone::Battlefield,
    );
    let ajani = walker(&mut game, player);
    for (card, amount) in [(source, 5), (ally, 19), (enemy, 4)] {
        game.add_counter(card, CounterKind::Loyalty, amount);
    }
    let ultimate = Action::AnnounceActivate {
        card: source,
        ability: 2,
        counter_payment: Counters::default(),
    };
    assert!(!game.legal_actions().contains(&ultimate));
    reject(&mut game, ultimate.clone());
    game.add_counter(ally, CounterKind::Loyalty, 1);
    assert!(game.legal_actions().contains(&ultimate));
    announce(&mut game, source, 2);
    pay(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::Loyalty), 5);

    // Only the activation is restricted. The stack item survives the loss of a Jace.
    game.move_object(ally, Zone::Hand);
    let bottom = game.state.players[opponent.index()].library[0];
    settle(&mut game);
    assert_eq!(
        game.state.players[opponent.index()].library.as_slice(),
        &[bottom]
    );
    assert_eq!(game.state.players[player.index()].library.len(), 8);
    assert_eq!(game.counter_count(ajani, CounterKind::Loyalty), 5);
}

#[test]
fn loyalty_counters_include_multicolored_walkers_with_the_requested_color() {
    let _rules = fixture_rules::activate(&[(named("Ajani, Caller of the Pride"), &FOLLOWERS)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = walker(&mut game, player);
    let red = put(
        &mut game,
        player,
        "Chandra, Hope's Beacon",
        Zone::Battlefield,
    );
    let multicolored = put(
        &mut game,
        player,
        "Nahiri, the Unforgiving",
        Zone::Battlefield,
    );
    let opposing = put(
        &mut game,
        opponent,
        "Chandra, Dressed to Kill",
        Zone::Battlefield,
    );
    for id in [red, multicolored, opposing] {
        game.add_counter(id, CounterKind::Loyalty, 2);
    }
    announce(&mut game, source, 0);
    pay(&mut game);
    settle(&mut game);
    for id in [red, multicolored] {
        assert_eq!(game.counter_count(id, CounterKind::Loyalty), 3);
    }
    assert_eq!(game.counter_count(opposing, CounterKind::Loyalty), 2);
    assert_eq!(game.counter_count(source, CounterKind::Loyalty), 5);
}

#[test]
fn actual_created_tokens_gain_noncopiable_haste_that_outlasts_their_sacrifice_trigger() {
    let _rules = fixture_rules::activate(&[(named("Ajani, Caller of the Pride"), &FOLLOWERS)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = walker(&mut game, player);
    put(&mut game, player, "Doubling Season", Zone::Battlefield);
    let first = game.state.objects.len() as CardId;
    announce(&mut game, source, 1);
    pay(&mut game);
    settle(&mut game);
    let originals = (first..first + 4).collect::<Vec<_>>();
    assert_eq!(game.state.objects.len() as CardId, first + 4);
    for &token in &originals {
        assert!(game.object_view(token).is_token());
        assert!(game.keywords(token).contains(Keywords::HASTE));
    }

    let copied = game.create_copy_groups_inner(
        opponent,
        &[TokenGroupView {
            token: FOLLOWER,
            amount: 1,
            tapped: false,
        }],
        &[Some(game.copiable_recipe(game.object_ref(first)))],
        None,
    )[0];
    assert!(!game.advance_entries());
    assert!(!game.keywords(copied.card).contains(Keywords::HASTE));
    game.record_control(game.object_ref(first), opponent, None);
    game.move_object(source, Zone::Exile);
    game.state.step = Step::Main2;
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    settle(&mut game);
    for &token in &originals[1..] {
        assert!(!game.on_battlefield(token));
    }
    assert!(game.on_battlefield(first));
    assert!(game.on_battlefield(copied.card));

    let turn = game.state.turn;
    for _ in 0..6 {
        if game.state.turn != turn {
            break;
        }
        act(&mut game, Action::Pass);
    }
    assert_eq!(game.state.active, opponent);
    assert!(game.keywords(first).contains(Keywords::HASTE));
    assert!(!game.keywords(copied.card).contains(Keywords::HASTE));
}
