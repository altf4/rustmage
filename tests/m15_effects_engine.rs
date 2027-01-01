//! Damage received, exact prevention recipients and ordering of replacement effects.

use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{
        authored::{CardRules, one},
        *,
    },
    engine::*,
};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn damage(game: &mut Game, events: &[DamageEvent]) {
    game.apply_damage_batch(events);
    assert!(!game.advance_replacements(false));
    game.state_based_actions();
    game.prepare_triggers();
}

fn choose_and_restore(game: &mut Game, action: Action) {
    let index = game
        .legal_actions()
        .iter()
        .position(|candidate| *candidate == action)
        .unwrap();
    let mut restored = scenario(Q);
    restored.restore(&game.snapshot()).unwrap();
    restored
        .apply_index(restored.actor().unwrap(), restored.revision(), index)
        .unwrap();
    act(game, action);
    assert_eq!(restored.snapshot(), game.snapshot());
}

#[test]
fn combat_received_tracks_one_total_per_batch_and_survives_lethal_damage() {
    const WALL: CardRules = CardRules {
        effect: Effect::Creature(0, 4),
        keywords: Keywords::DEFENDER,
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::SelfCombatDamaged,
            &[Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::DamageReceivedAmount,
            )],
        )],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &WALL)]);
    let mut game = scenario(Q);
    let wall = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    let red = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let green = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let hit = |id, amount, combat| DamageEvent {
        source: game.damage_source(id),
        target: Target::Card(wall),
        amount,
        combat,
        preventable: true,
    };
    let events = [hit(red, 3, true), hit(green, 2, true), hit(green, 1, false)];
    let mut split = game.clone();
    damage(&mut split, &events[2..]);
    assert!(split.state.stack.is_empty());
    damage(&mut split, &events[1..2]);
    settle(&mut split);
    assert_eq!(split.state.players[P.index()].life, 22);
    damage(&mut split, &events[..1]);
    settle(&mut split);
    assert_eq!(split.state.players[P.index()].life, 25);

    let mut protected = game.clone();
    protected.state.objects[wall as usize].gained_keywords = Keywords::PROTECTION_RED;
    damage(&mut protected, &events);
    settle(&mut protected);
    assert!(protected.on_battlefield(wall));
    assert_eq!(protected.state.players[P.index()].life, 22);

    damage(&mut game, &events);
    assert_eq!(game.object_view(wall).zone, Zone::Graveyard);
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(
        game.state.stack[0].damage_received.as_ref().unwrap().amount,
        5
    );
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 25);
}

const COLOR_SHIELD: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::ChooseColor,
            Instruction::PreventChosenColorDamageToTargetsThisTurn,
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn chosen_color_tracks_exact_recipients_live_sources_and_expiration() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &COLOR_SHIELD)]);
    for player in [P, Q] {
        let mut game = scenario(P);
        let creature = put(&mut game, player, "Aegis Turtle", Zone::Battlefield);
        let first = spawn(&mut game, P, opt, Zone::Hand);
        let second = spawn(&mut game, P, opt, Zone::Hand);
        for (shield, target) in [
            (first, Target::Card(creature)),
            (second, Target::Player(player)),
        ] {
            cast(&mut game, shield, Some(target));
            act(&mut game, Action::Pass);
            act(&mut game, Action::Pass);
            for color in ChoiceColor::ALL {
                assert!(
                    game.legal_actions()
                        .contains(&Action::ChooseResolutionColor { color })
                );
            }
            choose_and_restore(
                &mut game,
                Action::ChooseResolutionColor {
                    color: ChoiceColor::Red,
                },
            );
        }
        game.change_controller(game.object_ref(creature), player.other());
        let red = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
        let green = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
        let hit = |source, target, combat, preventable| DamageEvent {
            source,
            target,
            amount: 1,
            combat,
            preventable,
        };
        let red = game.damage_source(red);
        let green = game.damage_source(green);
        let events = [
            hit(red, Target::Card(creature), true, true),
            hit(red, Target::Player(player), false, true),
            hit(red, Target::Player(player.other()), false, true),
            hit(red, Target::Player(player), false, false),
            hit(green, Target::Card(creature), false, true),
        ];
        damage(&mut game, &events);
        assert_eq!(game.object_view(creature).damage, 1);
        assert_eq!(game.state.players[player.index()].life, 19);
        assert_eq!(game.state.players[player.other().index()].life, 19);
        let old = game.object_ref(creature);
        let blink = put(&mut game, P, "Momentary Blink", Zone::Hand);
        if player == P {
            game.change_controller(game.object_ref(creature), P);
        }
        cast(&mut game, blink, Some(Target::Card(creature)));
        settle(&mut game);
        assert_ne!(game.object_ref(creature), old);
        damage(&mut game, &events[..2]);
        assert_eq!(game.object_view(creature).damage, 1);
        assert_eq!(game.state.players[player.index()].life, 19);
        game.finish_cleanup();
        damage(&mut game, &events[1..2]);
        assert_eq!(game.state.players[player.index()].life, 18);
    }
}

const EMBLEM: Card = Card::from_catalogue_id(5338);
const CAP: CardRules = CardRules {
    effect: Effect::Emblem,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(
            0,
            ReplacementSpec::CapDamageToControllerOrPlaneswalker(1),
        )],
    }],
    ..CardRules::EMPTY
};

const CREATURE_SHIELD: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(
            0,
            ReplacementSpec::PreventEquippedDamageByControlledCreatureCount,
        )],
    }],
    ..CardRules::EMPTY
};

#[test]
fn emblem_caps_each_preventable_source_for_its_controller_and_walkers() {
    let _rules = fixture_rules::activate(&[(EMBLEM, &CAP)]);
    let mut game = scenario(Q);
    game.create_emblem(P, EMBLEM);
    let walker = put(
        &mut game,
        P,
        "Ajani, Adversary of Tyrants",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 5);
    let body = put(&mut game, P, "Aegis Turtle", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let own = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let hit = |card, target, combat, preventable| DamageEvent {
        source: game.damage_source(card),
        target,
        amount: 3,
        combat,
        preventable,
    };
    let events = [
        hit(enemy, Target::Player(P), true, true),
        hit(own, Target::Player(P), false, true),
        hit(enemy, Target::Card(walker), false, true),
        hit(own, Target::Card(walker), false, false),
        hit(enemy, Target::Card(body), false, true),
        hit(enemy, Target::Player(Q), false, true),
    ];
    // Multiple combat assignments from one source form one damage event per recipient.
    for (other, loss) in [(enemy, 1), (own, 2)] {
        let mut branch = game.clone();
        let mut points = [enemy, other].map(|id| hit(id, Target::Player(P), true, true));
        for event in &mut points {
            event.amount = 1;
        }
        damage(&mut branch, &points);
        assert_eq!(branch.state.players[P.index()].life, 20 - loss);
        for event in &mut points {
            event.target = Target::Card(walker);
        }
        damage(&mut branch, &points);
        assert_eq!(
            branch.counter_count(walker, CounterKind::Loyalty),
            if other == enemy { 4 } else { 3 }
        );
    }
    damage(&mut game, &events);
    assert_eq!(game.state.players[P.index()].life, 18);
    assert_eq!(game.state.players[Q.index()].life, 17);
    assert_eq!(game.object_view(body).damage, 3);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 1);
}

#[test]
fn emblem_applies_to_projected_mana_damage_without_advancing_the_game() {
    use rustmage_core::engine::{
        ability_world::CharacteristicWorld,
        funding::{FundingGoal, FundingState},
    };
    let _rules = fixture_rules::activate(&[(EMBLEM, &CAP)]);
    let mut game = scenario(Q);
    let source = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    game.create_emblem(Q, EMBLEM);
    let original = game.snapshot();
    let goal = FundingGoal {
        actor: Q,
        required: [0; 6],
        generic: 0,
        source: None,
        reserve: None,
    };
    let world = FundingState::from_game(&game, &goal);
    assert!(
        world.visit_mana_damage(game.object_ref(source), None, 3, &mut |projected| {
            assert_eq!(projected.damage_turn(Q).received_noncombat_amount, 1);
            assert_eq!(projected.life(Q), 19);
            true
        })
    );
    assert_eq!(game.snapshot(), original);
}

#[test]
fn player_chooses_prevention_order_against_a_doubler_for_emblem_and_equipment() {
    let gloves = Card::from_name("Rogue's Gloves").unwrap();
    let _rules = fixture_rules::activate(&[(EMBLEM, &CAP), (gloves, &CREATURE_SHIELD)]);
    for equipment in [true, false] {
        let mut game = scenario(Q);
        let tyrant = put(&mut game, Q, "Twinflame Tyrant", Zone::Battlefield);
        let target = put(&mut game, P, "Aegis Turtle", Zone::Battlefield);
        let shield = if equipment {
            let shield = spawn(&mut game, Q, gloves, Zone::Battlefield);
            assert!(game.attach_equipment(game.object_ref(shield), game.object_ref(target)));
            shield
        } else {
            let emblem = game.state.objects.len() as CardId;
            game.create_emblem(P, EMBLEM);
            emblem
        };
        let shock = put(&mut game, Q, "Shock", Zone::Hand);
        let recipient = if equipment {
            Target::Card(target)
        } else {
            Target::Player(P)
        };
        cast(&mut game, shock, Some(recipient));
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.actor(), Some(P));
        for (first, expected) in [(tyrant, if equipment { 3 } else { 1 }), (shield, 2)] {
            let mut fork = game.clone();
            let choice = fork.legal_actions().into_iter().find(|action| {
                matches!(action, Action::ChooseReplacement { source, .. } if source.card == first)
            }).unwrap();
            choose_and_restore(&mut fork, choice);
            settle(&mut fork);
            if equipment {
                assert_eq!(fork.object_view(target).damage, expected);
            } else {
                assert_eq!(fork.state.players[P.index()].life, 20 - expected);
            }
        }
    }
}

#[test]
fn equipped_prevention_samples_provider_control_before_each_simultaneous_batch() {
    let gloves = Card::from_name("Rogue's Gloves").unwrap();
    let _rules = fixture_rules::activate(&[(gloves, &CREATURE_SHIELD)]);
    let mut game = scenario(P);
    let shield = spawn(&mut game, Q, gloves, Zone::Battlefield);
    let target = put(&mut game, P, "Aegis Turtle", Zone::Battlefield);
    let first = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    assert!(game.attach_equipment(game.object_ref(shield), game.object_ref(target)));
    let hit = |game: &Game, source, card, amount, preventable| DamageEvent {
        source: game.damage_source(source),
        target: Target::Card(card),
        amount,
        combat: false,
        preventable,
    };
    let unprotected = hit(&game, first, target, 1, true);
    assert!(!game.damage_replacement_candidates_exist(&[unprotected]));
    let victim = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let events = [
        hit(&game, first, victim, 2, true),
        hit(&game, first, target, 2, true),
        hit(&game, second, target, 2, true),
        hit(&game, second, target, 1, false),
    ];
    damage(&mut game, &events);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(game.object_view(target).damage, 3);
    assert!(!game.damage_replacement_candidates_exist(&[unprotected]));
    game.change_controller(game.object_ref(shield), P);
    let event = hit(&game, first, target, 3, true);
    damage(&mut game, &[event]);
    assert_eq!(game.object_view(target).damage, 3);
}

#[test]
fn wide_batches_skip_unrelated_equipment_and_emblem_providers() {
    let gloves = Card::from_name("Rogue's Gloves").unwrap();
    let _rules = fixture_rules::activate(&[(EMBLEM, &CAP), (gloves, &CREATURE_SHIELD)]);
    for width in [40, 171] {
        let mut game = scenario(P);
        let dealer = put(&mut game, P, "Hill Giant", Zone::Battlefield);
        let source = game.damage_source(dealer);
        let mut events = Vec::new();
        let mut bearers = Vec::new();
        for _ in 0..width {
            let shield = spawn(&mut game, Q, gloves, Zone::Battlefield);
            let bearer = put(&mut game, Q, "Aegis Turtle", Zone::Battlefield);
            bearers.push(bearer);
            assert!(game.attach_equipment(game.object_ref(shield), game.object_ref(bearer)));
            game.create_emblem(Q, EMBLEM);
            events.push(DamageEvent {
                source,
                target: Target::Card(put(&mut game, P, "Bear Cub", Zone::Battlefield)),
                amount: 3,
                combat: false,
                preventable: true,
            });
        }
        // The same per-input allowance as the shared wide-doubler test.
        // Each event here contributes two unrelated printed providers.
        let allowance = 1024 + 64 * (game.state.static_sources.len() + events.len());
        Game::limit_next_legality_check(allowance);
        assert_eq!(
            game.check_work(|| game.damage_replacement_candidates_exist(&events)),
            Some(false)
        );
        for staged in [false, true] {
            Game::limit_next_legality_check(allowance);
            assert_eq!(
                game.check_work(|| game.sample_damage_prevention(&events, staged).is_none()),
                Some(true)
            );
        }
        for (event, &bearer) in events.iter_mut().zip(&bearers) {
            event.target = Target::Card(bearer);
        }
        damage(&mut game, &events);
        assert!(
            bearers
                .iter()
                .all(|&id| game.on_battlefield(id) && game.object_view(id).damage == 0)
        );
    }
}

#[test]
fn damage_to_target_and_you_is_one_batch_and_requires_a_legal_target() {
    const DEVIL: CardRules = CardRules {
        effect: Effect::Creature(1, 1),
        keywords: Keywords::LIFELINK,
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::DamageTargetAndController {
                damage: 1,
                controller_damage: 1,
            }],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &DEVIL)]);
    let mut game = scenario(P);
    let watcher = put(&mut game, P, "Ajani's Pridemate", Zone::Battlefield);
    let subject = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let source = spawn(&mut game, P, Card::GrizzlyBears, Zone::Hand);
    cast(&mut game, source, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let target = |id| Action::ChooseTarget {
        target: Target::Card(id),
    };
    assert!(game.legal_actions().contains(&target(source)));
    reject(&mut game, Action::FinishTargets);
    choose_and_restore(&mut game, target(subject));
    let mut stale = game.clone();
    stale.move_object(subject, Zone::Hand);
    stale.move_object(subject, Zone::Battlefield);
    settle(&mut stale);
    assert_eq!(stale.state.players[P.index()].life, 20);
    assert_eq!(stale.object_view(subject).damage, 0);
    assert_eq!(stale.counter_count(watcher, CounterKind::PlusOne), 0);

    let mut stolen = game.clone();
    stolen.change_controller(stolen.object_ref(source), Q);
    settle(&mut stolen);
    assert_eq!(stolen.state.players[P.index()].life, 19);
    assert_eq!(stolen.state.players[Q.index()].life, 22);
    assert_eq!(stolen.object_view(subject).damage, 1);

    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 21);
    assert_eq!(game.state.players[Q.index()].life, 20);
    assert_eq!(game.object_view(subject).damage, 1);
    assert_eq!(game.counter_count(watcher, CounterKind::PlusOne), 1);
}

#[test]
fn coin_loss_damages_only_the_original_source_and_replays_after_departure() {
    const UPKEEP: CardRules = CardRules {
        effect: Effect::Creature(1, 2),
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::YOUR_UPKEEP,
            &[
                Instruction::create_tokens(Card::from_catalogue_id(5302), 1),
                Instruction::IfCoinFlipWon { skip: 1 },
                Instruction::Skip(1),
                Instruction::DamageSource(2),
            ],
        )],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &UPKEEP)]);
    let mut initial = scenario(P);
    let id = spawn(&mut initial, P, Card::GrizzlyBears, Zone::Battlefield);
    initial.begin_step(Step::Upkeep);
    initial.prepare_triggers();
    act(&mut initial, Action::Pass);
    let mut seen = [false; 2];
    for _ in 0..32 {
        let mut game = initial.clone();
        let face = initial.state.rng.below(2) as usize;
        if std::mem::replace(&mut seen[face], true) {
            continue;
        }
        let mut blinked = game.clone();
        blinked.move_object(id, Zone::Exile);
        blinked.move_object(id, Zone::Battlefield);
        choose_and_restore(&mut blinked, Action::Pass);
        choose_and_restore(&mut game, Action::Pass);
        for branch in [&game, &blinked] {
            assert_eq!(branch.state.rng, initial.state.rng);
            assert_eq!(branch.controlled_token_ids(P).count(), 1);
        }
        assert_eq!(blinked.object_view(id).zone, Zone::Battlefield);
        assert_eq!(blinked.object_view(id).damage, 0);
        assert_eq!(
            game.object_view(id).zone,
            if face == 0 {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
        if seen == [true; 2] {
            break;
        }
    }
    assert_eq!(seen, [true; 2]);
}

const LINKED_DAMAGE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Union(&[
                TargetRule::PLAYER,
                TargetRule::PLANESWALKER,
            ])),
            TargetSpec::up_to(
                1,
                TargetRule::Grouped {
                    base: &TargetRule::CREATURE,
                    constraint: TargetGroupConstraint::ControllerOfPlayerGroup(0),
                },
            ),
        ]),
        &[
            Instruction::DamageByGroup { first: 1, other: 1 },
            Instruction::SelectGroup(1),
            Instruction::prevent_blocking(Subject::Targets),
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn linked_damage_uses_the_chosen_walkers_current_or_departed_controller() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &LINKED_DAMAGE)]);
    let mut game = scenario(P);
    let spell = spawn(&mut game, P, Card::Divination, Zone::Hand);
    let walker = put(
        &mut game,
        P,
        "Ajani, Adversary of Tyrants",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 5);
    game.change_controller(game.object_ref(walker), Q);
    let own = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let target = |id| Action::ChooseTarget {
        target: Target::Card(id),
    };
    act(&mut game, Action::AnnounceCast { card: spell });
    let mut player = game.clone();
    act(
        &mut player,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    reject(&mut player, target(other));
    act(&mut player, target(own));
    pay(&mut player);
    settle(&mut player);
    assert_eq!(player.state.players[P.index()].life, 19);
    assert_eq!(player.object_view(own).damage, 1);
    act(&mut game, target(walker));
    reject(&mut game, target(own));
    assert!(game.legal_actions().contains(&target(other)));
    let mut omit = game.clone();
    act(&mut omit, Action::FinishTargets);
    pay(&mut omit);
    settle(&mut omit);
    assert_eq!(omit.counter_count(walker, CounterKind::Loyalty), 4);
    assert_eq!(omit.object_view(other).damage, 0);

    choose_and_restore(&mut game, target(other));
    pay(&mut game);
    let mut stolen = game.clone();
    stolen.change_controller(stolen.object_ref(walker), P);
    settle(&mut stolen);
    assert_eq!(stolen.counter_count(walker, CounterKind::Loyalty), 4);
    assert_eq!(stolen.object_view(other).damage, 0);
    assert!(stolen.can_block_pair(other, own));

    let mut departed = game.clone();
    departed.move_object(walker, Zone::Graveyard);
    departed.move_object(walker, Zone::Battlefield);
    departed.set_counters(walker, Counters::of(CounterKind::Loyalty, 5));
    settle(&mut departed);
    assert_eq!(departed.counter_count(walker, CounterKind::Loyalty), 5);
    assert_eq!(departed.object_view(other).damage, 1);
    assert!(!departed.can_block_pair(other, own));

    game.add_counter(other, CounterKind::Shield, 1);
    settle(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 4);
    assert_eq!(game.object_view(other).damage, 0);
    assert!(!game.can_block_pair(other, own));
    game.finish_cleanup();
    assert!(!game.keywords(other).contains(Keywords::CANT_BLOCK));
}

#[test]
fn linked_damage_rechecks_copied_slots_and_combines_a_creature_walkers_hits() {
    const COPY: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::SPELL),
            &[Instruction::CopyTargetSpell {
                group: 0,
                retarget: true,
                exceptions: CopyExceptions::NONE,
            }],
        ),
        ..CardRules::EMPTY
    };
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(Card::Divination, &LINKED_DAMAGE), (opt, &COPY)]);
    let mut game = scenario(P);
    let walker = put(
        &mut game,
        Q,
        "Ajani, Adversary of Tyrants",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 5);
    game.change_object_form(
        game.object_ref(walker),
        AnimationSpec {
            creature_types: AnimationCreatureTypes::Named(&["Frog"]),
            base: Some((4, 4)),
            ..AnimationSpec::UNTIL_END_OF_TURN
        },
        AnimationTypeMode::AddCreature,
    );
    let spell = spawn(&mut game, P, Card::Divination, Zone::Hand);
    let own = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    announce(
        &mut game,
        spell,
        &[Target::Card(walker), Target::Card(walker)],
    );

    let mut shielded = game.clone();
    shielded.add_counter(walker, CounterKind::Shield, 1);
    settle(&mut shielded);
    assert_eq!(shielded.counter_count(walker, CounterKind::Shield), 0);
    assert_eq!(shielded.counter_count(walker, CounterKind::Loyalty), 5);
    assert_eq!(shielded.object_view(walker).damage, 0);
    assert!(!shielded.can_block_pair(walker, own));

    let copy = spawn(&mut game, P, opt, Zone::Hand);
    cast(&mut game, copy, Some(Target::Spell(spell)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(
        &mut game,
        Action::SetStackTarget {
            index: 0,
            target: Target::Player(P),
        },
    );
    reject(&mut game, Action::FinishStackTargets);
    act(
        &mut game,
        Action::SetStackTarget {
            index: 1,
            target: Target::Card(own),
        },
    );
    choose_and_restore(&mut game, Action::FinishStackTargets);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 19);
    assert_eq!(game.object_view(own).damage, 1);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 3);
    assert_eq!(game.object_view(walker).damage, 2);
}

const REPEATED_COPIES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileTopLibrary {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(10),
                result: LibraryExile::Remember,
            },
            Instruction::CopyRememberedExileCastFreeRepeated {
                kinds: INSTANT_OR_SORCERY,
                copies: 3,
            },
        ],
    ),
    ..CardRules::EMPTY
};

fn offer_copies(game: &mut Game, card: Card) {
    let spell = spawn(game, P, card, Zone::Hand);
    cast(game, spell, None);
    game.state.players[P.index()].mana = [0; 6];
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn cast_copy(object: ObjectRef) -> Action {
    Action::CastExiledDuringResolution {
        object,
        face: CastFace::Normal,
    }
}

#[test]
fn copied_exile_choice_is_mandatory_and_only_current_batch_copies_can_be_cast() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &REPEATED_COPIES)]);
    let mut game = scenario(P);
    let outside = put(&mut game, P, "Shock", Zone::Exile);
    let private = put(&mut game, P, "Shock", Zone::Library);
    for _ in 0..7 {
        put(&mut game, P, "Island", Zone::Library);
    }
    let artifact = put(&mut game, P, "Short Bow", Zone::Library);
    let original = put(&mut game, P, "Shock", Zone::Library);
    let other = put(&mut game, P, "Divination", Zone::Library);
    let stale = game.object_ref(original);
    offer_copies(&mut game, opt);
    assert_eq!(game.object_view(private).zone, Zone::Library);
    let physical = game.object_ref(original);
    let alternate = game.object_ref(other);
    for viewer in [P, Q] {
        let seen = game.observe(viewer);
        assert!(!seen.objects.iter().any(|row| row.id == private));
        let choice = seen.effect_choice.unwrap();
        assert!(!choice.optional);
        assert_eq!(choice.required[P.index()], 1);
        assert_eq!(choice.candidates.len(), 2);
        assert!(choice.candidates.contains(&physical));
        assert!(choice.candidates.contains(&alternate));
    }
    for object in [stale, game.object_ref(outside), game.object_ref(artifact)] {
        reject(&mut game, Action::ChooseEffectObject { object });
    }
    reject(&mut game, Action::DeclineEffectPayment);
    choose_and_restore(&mut game, Action::ChooseEffectObject { object: physical });
    let copies = game.observe(P).resolution_free_casts.unwrap().remaining;
    assert_eq!(copies.len(), 3);
    for (i, &copy) in copies.iter().enumerate() {
        assert!(!copies[..i].contains(&copy));
        assert_ne!(copy, physical);
        assert_eq!(
            game.object_view(copy.card).card,
            game.object_view(original).card
        );
    }
    reject(&mut game, cast_copy(physical));
    reject(&mut game, cast_copy(alternate));

    for count in 0..=3 {
        let mut branch = game.clone();
        for &copy in &copies[..count] {
            choose_and_restore(&mut branch, cast_copy(copy));
            act(
                &mut branch,
                Action::ChooseTarget {
                    target: Target::Player(Q),
                },
            );
            if matches!(branch.state.pending, Pending::PayCosts { .. }) {
                pay(&mut branch);
            }
            let receipt = branch.state.stack.last().unwrap().cast.unwrap();
            assert_eq!(
                (receipt.origin, receipt.method, receipt.payment),
                (Zone::Exile, CastMethod::Free, [0; 6])
            );
            reject(&mut branch, cast_copy(copy));
        }
        if count < 3 {
            act(&mut branch, Action::FinishResolutionCasts);
        }
        assert_eq!(branch.state.stack.len(), count);
        settle(&mut branch);
        assert_eq!(branch.state.players[Q.index()].life, 20 - 2 * count as i128);
        for copy in &copies {
            assert_eq!(branch.state.objects[copy.card as usize].zone, Zone::Outside);
        }
        assert_eq!(branch.object_ref(original), physical);
        assert_eq!(branch.object_view(original).zone, Zone::Exile);
        assert_eq!(branch.object_ref(other), alternate);
    }
}

#[test]
fn repeated_exile_copies_keep_mandatory_costs_and_force_zero_for_x() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &REPEATED_COPIES)]);
    let mut base = scenario(P);
    let mut empty = base.clone();
    offer_copies(&mut empty, opt);
    assert_eq!(empty.state.pending, Pending::Priority);
    assert!(empty.state.players[P.index()].library.is_empty());

    let mut variable = base.clone();
    let x_card = put(&mut variable, P, "Banefire", Zone::Library);
    offer_copies(&mut variable, opt);
    let copies = variable.observe(P).resolution_free_casts.unwrap().remaining;
    assert_eq!(copies.len(), 3);
    act(&mut variable, cast_copy(copies[1]));
    reject(&mut variable, Action::ChooseX { value: 1 });
    if variable
        .legal_actions()
        .contains(&Action::ChooseX { value: 0 })
    {
        act(&mut variable, Action::ChooseX { value: 0 });
    }
    act(
        &mut variable,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    if matches!(variable.state.pending, Pending::PayCosts { .. }) {
        pay(&mut variable);
    }
    act(&mut variable, Action::FinishResolutionCasts);
    settle(&mut variable);
    assert_eq!(variable.state.players[Q.index()].life, 20);
    assert_eq!(variable.object_view(x_card).zone, Zone::Exile);

    let answer = put(&mut base, P, "Demand Answers", Zone::Library);
    let mut unavailable = base.clone();
    offer_copies(&mut unavailable, opt);
    assert_eq!(unavailable.state.pending, Pending::Priority);
    assert_eq!(unavailable.object_view(answer).zone, Zone::Exile);

    let fuel = put(&mut base, P, "Short Bow", Zone::Battlefield);
    let object = base.object_ref(fuel);
    offer_copies(&mut base, opt);
    let copies = base.observe(P).resolution_free_casts.unwrap().remaining;
    act(&mut base, cast_copy(copies[0]));
    act(&mut base, Action::ChooseAdditionalCost { object });
    if matches!(base.state.pending, Pending::CastCosts { .. }) {
        choose(&mut base, |action| {
            matches!(action, Action::ChooseCastCost { .. })
        });
    }
    pay(&mut base);
    assert_eq!(base.object_view(fuel).zone, Zone::Graveyard);
    reject(&mut base, cast_copy(copies[1]));
    act(&mut base, Action::FinishResolutionCasts);
    assert_eq!(base.object_view(answer).zone, Zone::Exile);
}

#[test]
fn distinct_damage_slots_mix_players_walkers_and_battles_and_keep_original_amounts() {
    const SLOT: TargetSpec = TargetSpec::one(TargetRule::Grouped {
        base: &TargetRule::Any,
        constraint: TargetGroupConstraint::DistinctOccurrences,
    });
    const CONE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Groups(&[SLOT; 3]),
            &[Instruction::DamageByGroupAmounts {
                amounts: &[1, 2, 3],
                exile_if_dies: None,
            }],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::Divination, &CONE)]);
    let mut game = scenario(P);
    let spell = spawn(&mut game, P, Card::Divination, Zone::Hand);
    reject(&mut game, Action::AnnounceCast { card: spell });
    let walker = put(
        &mut game,
        Q,
        "Ajani, Adversary of Tyrants",
        Zone::Battlefield,
    );
    let battle = put(&mut game, P, "@fixture/siege-front", Zone::Battlefield);
    game.set_battle_protector(game.object_ref(battle), Q);
    game.add_counter(battle, CounterKind::Defense, 6);
    game.add_counter(walker, CounterKind::Loyalty, 5);
    act(&mut game, Action::AnnounceCast { card: spell });
    let player = Action::ChooseTarget {
        target: Target::Player(Q),
    };
    let second = Action::ChooseTarget {
        target: Target::Card(walker),
    };
    act(&mut game, player.clone());
    reject(&mut game, player.clone());
    act(&mut game, second.clone());
    reject(&mut game, player);
    reject(&mut game, second);
    choose_and_restore(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(battle),
        },
    );
    pay(&mut game);
    let mut stale = game.clone();
    stale.move_object(walker, Zone::Exile);
    settle(&mut stale);
    settle(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 3);
    for branch in [&game, &stale] {
        assert_eq!(branch.state.players[Q.index()].life, 19);
        assert_eq!(branch.counter_count(battle, CounterKind::Defense), 3);
    }
}
