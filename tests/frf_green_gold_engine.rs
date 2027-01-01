//! Resolution checks, actual damage and typed graveyard choices.
use crate::support::*;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn greatest_toughness_checks_ties_and_empty_battlefields_only_when_resolving() {
    const DRAW: CardRules = CardRules {
        effect: Effect::Creature(3, 1),
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::YOUR_UPKEEP,
            &[
                Instruction::If {
                    guard: StepGuard::ControlsGreatestCreatureToughness,
                    skip: 1,
                },
                Instruction::draw(1),
            ],
        )],
        ..CardRules::EMPTY
    };
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &DRAW)]);
    let mut game = scenario(P);
    let source = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    let enemy = put(&mut game, Q, "Aegis Turtle", Zone::Battlefield);
    game.begin_step(Step::Upkeep);
    game.give_priority();
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    let mut losing = game.clone();
    settle(&mut losing);
    assert_eq!(losing.state.players[0].cards_drawn_this_turn, 0);
    let mut empty = game.clone();
    empty.move_object(source, Zone::Exile);
    empty.move_object(enemy, Zone::Exile);
    settle(&mut empty);
    assert_eq!(empty.state.players[0].cards_drawn_this_turn, 0);
    put(&mut game, P, "Aegis Turtle", Zone::Battlefield);
    settle(&mut game);
    assert_eq!(game.state.players[0].cards_drawn_this_turn, 1);
}

#[test]
fn grouped_blocker_hits_use_actual_positive_combat_damage_in_each_batch() {
    const DEALER: CardRules = CardRules {
        effect: Effect::Creature(6, 6),
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::SourceDealtCombatDamageToOneOrMoreBlockers,
            &[Instruction::gain_life(1)],
        )],
        ..CardRules::EMPTY
    };
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &DEALER)]);
    let mut game = scenario(P);
    let dealer = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    let a = put(&mut game, Q, "Aegis Turtle", Zone::Battlefield);
    let b = put(&mut game, Q, "Aegis Turtle", Zone::Battlefield);
    let other = put(&mut game, Q, "Aegis Turtle", Zone::Battlefield);
    game.state.blocking = vec![a, b].into();
    let source = game.damage_source(dealer);
    let hit = |id, amount, combat| DamageEvent {
        source,
        target: Target::Card(id),
        amount,
        combat,
        preventable: true,
    };
    game.apply_damage_batch(&[hit(a, 0, true), hit(b, 1, false), hit(other, 1, true)]);
    game.advance_replacements(true);
    assert!(game.state.pending_triggers.is_empty());
    for expected in [1, 2] {
        game.apply_damage_batch(&[hit(a, 1, true), hit(b, 1, true)]);
        game.advance_replacements(true);
        assert_eq!(game.state.pending_triggers.len(), expected);
    }
}

#[test]
fn reciprocal_toughness_damage_keeps_source_keywords_and_does_not_trigger_fight() {
    const DEALER: CardRules = CardRules {
        effect: Effect::Creature(1, 3),
        keywords: Keywords::LIFELINK.union(Keywords::DEATHTOUCH),
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::ControlledCreatureFights,
            &[Instruction::gain_life(10)],
        )],
        ..CardRules::EMPTY
    };
    const EXCHANGE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::YOUR_CREATURE),
                TargetSpec::one(TargetRule::OPPOSING_CREATURE),
            ]),
            &[Instruction::ExchangeToughnessDamage {
                first: 0,
                second: 1,
            }],
        ),
        ..CardRules::EMPTY
    };
    let spell = Card::from_name("Opt").unwrap();
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &DEALER), (spell, &EXCHANGE)]);
    let mut game = scenario(P);
    let a = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    let b = put(&mut game, Q, "Aegis Turtle", Zone::Battlefield);
    let spell = spawn(&mut game, P, spell, Zone::Hand);
    announce(&mut game, spell, &[Target::Card(a), Target::Card(b)]);
    let mut stale = game.clone();
    stale.move_object(b, Zone::Exile);
    stale.move_object(b, Zone::Battlefield);
    settle(&mut stale);
    assert_eq!(stale.object_view(a).damage, 0);
    assert_eq!(stale.object_view(b).damage, 0);
    assert_eq!(stale.observe(P).players[0].life, 20);
    game.set_counters(a, Counters::of(CounterKind::PlusOne, 1));
    settle(&mut game);
    assert_eq!(game.observe(P).players[0].life, 24);
    for id in [a, b] {
        assert_eq!(game.object_view(id).zone, Zone::Graveyard);
    }
}

fn manifest(game: &mut Game, card: Card) -> ObjectRef {
    let id = spawn(game, P, card, Zone::Library);
    let entry = game
        .face_down_entry(game.object_ref(id), P, FaceDownCause::Manifest, false)
        .unwrap();
    game.stage_entries(vec![entry], None);
    assert!(!game.advance_entries());
    game.observe(P).face_down_permanents.last().unwrap().object
}

#[test]
fn face_up_fight_includes_self_and_rechecks_the_event_incarnation_before_the_offer() {
    const WATCHER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::ControlledPermanentTurnedFaceUpIfCreature,
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::OPPOSING_CREATURE)),
            program: &[
                Instruction::may(1),
                Instruction::FightEventCreatureWithTarget(0),
            ],
        }],
        ..CardRules::EMPTY
    };
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &WATCHER)]);
    for itself in [false, true] {
        let mut game = scenario(P);
        let target = put(&mut game, Q, "Aegis Turtle", Zone::Battlefield);
        let subject = if itself {
            manifest(&mut game, Card::GrizzlyBears)
        } else {
            spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
            manifest(&mut game, Card::from_name("Bear Cub").unwrap())
        };
        assert!(game.turn_manifest_face_up(subject, P));
        game.give_priority();
        game.prepare_triggers();
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        let mut stale = game.clone();
        stale.move_object(subject.card, Zone::Exile);
        stale.move_object(subject.card, Zone::Battlefield);
        settle(&mut stale);
        assert_eq!(stale.object_view(target).damage, 0);
        pass_pair(&mut game);
        act(&mut game, Action::ChooseOptional { accept: true });
        settle(&mut game);
        assert_eq!(game.object_view(target).damage, 2);
    }
}

#[test]
fn temporary_death_grant_snapshots_the_face_up_nontokens_at_resolution() {
    const GRANT: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::YOUR_CREATURES,
                predicates: &[TargetPredicate::Nontoken, TargetPredicate::FaceUp],
                effect: BattlefieldGroupEffect::GrantTrigger {
                    stats: Stats {
                        power: 0,
                        toughness: 0,
                    },
                    keywords: Keywords::NONE,
                    ability: 0,
                },
            }],
        ),
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::Granted(&TriggerCondition::SelfDies),
            &[Instruction::gain_life(1)],
        )],
        ..CardRules::EMPTY
    };
    let spell = Card::from_name("Opt").unwrap();
    let _fixture = fixture_rules::activate(&[(spell, &GRANT)]);
    let mut game = scenario(P);
    let own = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let stolen = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let opposing = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let hidden = manifest(&mut game, Card::GrizzlyBears);
    let token = game.create_token_batch_capture(P, Card::DrakeToken, 1, false, None, true)[0];
    let spell = spawn(&mut game, P, spell, Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    let late = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    game.change_controller(game.object_ref(stolen), Q);
    assert!(game.turn_manifest_face_up(hidden, P));
    let moves = game.move_objects_raw(
        &[own, stolen, opposing, hidden.card, token.card, late],
        Zone::Graveyard,
    );
    game.finish_zone_events(&moves, &[]);
    game.give_priority();
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.observe(P).players[0].life, 21);
    assert_eq!(game.observe(P).players[1].life, 21);
}

const RETURN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::mill(PlayerSet::Controller, 4),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ReturnGraveyardTypesToHand(CREATURE_KIND | LAND_KIND),
                players: PlayerSet::Controller,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(2),
                optional_skip: None,
            },
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn return_types_maximizes_distinct_slots_and_keeps_both_picks_until_commit() {
    let spell = Card::from_name("Opt").unwrap();
    let _fixture = fixture_rules::activate(&[(spell, &RETURN)]);
    for dual in [false, true] {
        let mut game = scenario(P);
        let old = put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
        let another = put(&mut game, P, "Bear Cub", Zone::Graveyard);
        let foreign = put(&mut game, Q, "Forest", Zone::Graveyard);
        let land = dual.then(|| {
            let id = put(&mut game, P, "Forest", Zone::Graveyard);
            game.set_copy_recipe(
                game.object_ref(id),
                CopyRecipe::new(Card::Forest).with_exceptions(CopyExceptions {
                    add_card_types: CREATURE_KIND,
                    ..CopyExceptions::NONE
                }),
            );
            assert_eq!(game.current_kinds(id) & 3, 3);
            id
        });
        for _ in 0..4 {
            put(&mut game, P, "Shock", Zone::Library);
        }
        let spell = spawn(&mut game, P, spell, Zone::Hand);
        cast(&mut game, spell, None);
        pass_pair(&mut game);
        let choice = game.observe(P).effect_choice.unwrap();
        assert_eq!(choice.required[0], if dual { 2 } else { 1 });
        assert!(!choice.optional);
        let select = |game: &Game, id| Action::SelectGraveyardReturn {
            object: game.object_ref(id),
        };
        let wrong = select(&game, foreign);
        reject(&mut game, wrong);
        let first = select(&game, old);
        if let Some(land) = land {
            let second = select(&game, land);
            let mut reversed = game.clone();
            act(&mut reversed, second.clone());
            assert_eq!(reversed.object_view(land).zone, Zone::Graveyard);
            act(&mut reversed, first.clone());
            settle(&mut reversed);
            assert_eq!(reversed.object_view(old).zone, Zone::Hand);
            assert_eq!(reversed.object_view(land).zone, Zone::Hand);
            act(&mut game, first.clone());
            assert_eq!(game.object_view(old).zone, Zone::Graveyard);
            reject(&mut game, first);
            let wrong = select(&game, another);
            reject(&mut game, wrong);
            act(&mut game, second);
            assert_eq!(game.object_view(land).zone, Zone::Hand);
        } else {
            act(&mut game, first);
        }
        settle(&mut game);
        assert_eq!(game.object_view(old).zone, Zone::Hand);
        assert_eq!(game.object_view(another).zone, Zone::Graveyard);
    }
}
