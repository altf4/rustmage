//! Live subtype ward grants and historical excess-damage qualification.
mod support;

use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::engine::characteristic_layers::AnimationTypeMode;
use rustmage_core::{cards::*, engine::*};
use support::*;

const DRAGON: Card = Card::from_catalogue_id(5293);
const WARD_TWO: &[Instruction] = &[Instruction::CounterUnlessPay {
    cost: ManaCost {
        colored: [0; 6],
        generic: 2,
    },
    subject: CounterSubject::Related,
    exile: false,
    unpaid_skip: 0,
}];
const WARD_DRAGON_GROUP: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 2,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::ControlledPermanentWard {
        filter: ControlledPermanentFilter {
            subtype: Some("Dragon"),
            ..ControlledPermanentFilter::ANY
        },
        other: true,
        ability: 1,
    }],
}];
const OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING,
    static_groups: WARD_DRAGON_GROUP,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Ward,
            targets: TargetPlan::NONE,
            program: WARD_TWO,
        },
        TriggeredAbility {
            condition: TriggerCondition::Granted(&TriggerCondition::Ward),
            targets: TargetPlan::NONE,
            program: WARD_TWO,
        },
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                guard: StepGuard::OpponentPermanentDealtExcessDamageThisTurn,
                event: &TriggerCondition::AtStep {
                    step: TriggerStep::End,
                    relation: CastRelation::You,
                    guard: StepGuard::Always,
                },
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                token: DRAGON,
                amount: 1,
                tapped: false,
            }],
        },
    ],
    ..CardRules::EMPTY
};
const PRINTED_WARD: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Ward,
        targets: TargetPlan::NONE,
        program: &[Instruction::CounterUnlessPay {
            cost: ManaCost {
                colored: [0; 6],
                generic: 1,
            },
            subject: CounterSubject::Related,
            exile: false,
            unpaid_skip: 0,
        }],
    }],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn observer() -> Card {
    named("Shivan Dragon")
}

fn end_step(game: &mut Game) {
    game.begin_step(Step::End);
    game.give_priority();
    game.prepare_triggers();
}

fn dragon_tokens(game: &Game, player: Player) -> usize {
    game.controlled_token_ids(player)
        .filter(|&id| game.object_view(id).card == DRAGON)
        .count()
}

fn hit(game: &Game, source: CardId, recipient: CardId, amount: i128) -> DamageEvent {
    DamageEvent {
        source: game.damage_source(source),
        target: Target::Card(recipient),
        amount,
        combat: false,
        preventable: true,
    }
}

#[test]
fn other_dragons_keep_independent_numeric_ward_abilities() {
    let dragon = named("Nova Hellkite");
    let _rules = fixture_rules::activate(&[(observer(), &OBSERVER), (dragon, &PRINTED_WARD)]);
    for controller in [Player::P0, Player::P1] {
        let caster = controller.other();
        let mut base = scenario(caster);
        let provider = spawn(&mut base, controller, observer(), Zone::Battlefield);
        let other_dragon = spawn(&mut base, controller, dragon, Zone::Battlefield);
        let ordinary = put(&mut base, controller, "Grizzly Bears", Zone::Battlefield);
        let opposing_dragon = spawn(&mut base, caster, dragon, Zone::Battlefield);
        for (target, expected) in [
            (provider, &[2u32][..]),
            (other_dragon, &[1, 2][..]),
            (ordinary, &[][..]),
            (opposing_dragon, &[][..]),
        ] {
            let mut game = base.clone();
            let spell = put(&mut game, caster, "Unsummon", Zone::Hand);
            cast(&mut game, spell, Some(Target::Card(target)));
            if target == other_dragon {
                assert_eq!(game.state.ordering_triggers.len(), 2);
                let grant = game
                    .state
                    .ordering_triggers
                    .iter()
                    .find_map(|ward| ward.attachment_trigger.as_ref())
                    .unwrap();
                assert_eq!(grant.grantor, game.object_ref(provider));
                // Both queued templates survive the grantor's departure.
                game.move_object(provider, Zone::Exile);
            }
            let mut paid = Vec::new();
            for _ in 0..20 {
                if game.state.stack.is_empty()
                    && game.state.resolving.is_none()
                    && game.state.pending == Pending::Priority
                {
                    break;
                }
                if let Some(window) = game.observe(caster).resolution_payment {
                    let generic = window.cost.generic;
                    paid.push(generic);
                    act(
                        &mut game,
                        Action::PayResolutionMana {
                            payment: [0, 0, 0, 0, 0, generic],
                        },
                    );
                } else if matches!(game.state.pending, Pending::OrderTriggers { .. }) {
                    choose(&mut game, |action| {
                        matches!(action, Action::PutTrigger { .. })
                    });
                } else {
                    act(&mut game, Action::Pass);
                }
            }
            paid.sort_unstable();
            assert_eq!(paid, expected);
            assert_eq!(game.object_view(target).zone, Zone::Hand);
        }
    }
}

#[test]
fn simultaneous_hits_count_before_entry_and_follow_the_recipient_at_damage_time() {
    let _rules = fixture_rules::activate(&[(observer(), &OBSERVER)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let first = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let second = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
        let target = put(&mut game, opponent, "Aegis Turtle", Zone::Battlefield);
        game.state.objects[target as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
        let batch = [hit(&game, first, target, 3), hit(&game, second, target, 3)];
        let mut exact = game.clone();
        exact.apply_damage_batch(&[
            batch[0],
            DamageEvent {
                amount: 2,
                ..batch[1]
            },
        ]);
        assert!(!exact.opponent_permanent_dealt_excess_damage(player));

        game.apply_damage_batch(&batch);
        assert_eq!(game.object_view(target).damage, 6);
        assert!(game.opponent_permanent_dealt_excess_damage(player));
        assert!(!game.opponent_permanent_dealt_excess_damage(opponent));
        let source = spawn(&mut game, player, observer(), Zone::Battlefield);
        let target = game.object_ref(target);
        game.change_controller(target, player);
        assert!(game.opponent_permanent_dealt_excess_damage(player));
        assert!(!game.opponent_permanent_dealt_excess_damage(opponent));
        let before_end = game.snapshot();
        end_step(&mut game);
        assert_eq!(game.state.stack.len(), 1);
        assert_eq!(game.state.stack[0].source.unwrap().id, source);
        assert_eq!(dragon_tokens(&game, player), 0);

        let mut indexed = game.clone();
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == Action::Pass)
            .unwrap();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut game, Action::Pass);
        assert_eq!(game.snapshot(), indexed.snapshot());
        settle(&mut game);
        assert_eq!(dragon_tokens(&game, player), 1);
        let token = game.controlled_token_ids(player).next().unwrap();
        assert!(game.has_subtype(token, "Dragon"));
        assert!(game.keywords(token).contains(Keywords::FLYING));
        assert_eq!(
            (stats(&game, token), game.object_view(token).colors),
            ((4, 4), 8)
        );

        indexed.restore(&before_end).unwrap();
        indexed.move_object(target.card, Zone::Exile);
        end_step(&mut indexed);
        settle(&mut indexed);
        assert_eq!(dragon_tokens(&indexed, player), 1);

        for _ in 0..16 {
            if game.state.turn > 3 {
                break;
            }
            act(&mut game, Action::Pass);
        }
        assert!(game.state.turn > 3);
        assert!(!game.opponent_permanent_dealt_excess_damage(player));
    }
}

#[test]
fn protection_leaves_exact_loyalty_damage_and_deathtouch_does_not_lower_loyalty() {
    let _rules = fixture_rules::activate(&[(observer(), &OBSERVER)]);
    for effect in [false, true] {
        let player = Player::P1;
        let mut game = scenario(player);
        let red = spawn(&mut game, player, observer(), Zone::Battlefield);
        let blue = put(&mut game, player, "Aegis Turtle", Zone::Battlefield);
        game.state.objects[blue as usize].gained_keywords = Keywords::DEATHTOUCH;
        let walker = put(
            &mut game,
            player.other(),
            "Chandra, Flameshaper",
            Zone::Battlefield,
        );
        game.add_counter(walker, CounterKind::Loyalty, 3);
        if effect {
            game.state.objects[walker as usize].gained_keywords = Keywords::PROTECTION_RED;
        }
        let batch = [hit(&game, red, walker, 1), hit(&game, blue, walker, 3)];
        game.apply_damage_batch(&batch);
        assert!(!game.advance_replacements(false));
        assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 0);
        assert_eq!(game.opponent_permanent_dealt_excess_damage(player), !effect);
        game.give_priority();
        game.prepare_triggers();
        end_step(&mut game);
        settle(&mut game);
        assert_eq!(dragon_tokens(&game, player), usize::from(!effect));
    }
}

#[test]
fn battle_counts_only_with_a_qualifying_type_and_uses_the_lowest_live_threshold() {
    let player = Player::P0;
    let mut base = scenario(player);
    let attacker = put(&mut base, player, "Grizzly Bears", Zone::Battlefield);
    let battle = put(
        &mut base,
        player.other(),
        "Invasion of Belenon",
        Zone::Battlefield,
    );
    base.add_counter(battle, CounterKind::Defense, 2);
    for animated in [false, true] {
        let mut game = base.clone();
        if animated {
            game.change_object_form(
                game.object_ref(battle),
                AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Unchanged,
                    base: Some((5, 5)),
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::EndOfTurn,
                },
                AnimationTypeMode::AddCreature,
            );
        }
        let event = hit(&game, attacker, battle, 3);
        game.apply_damage_batch(&[event]);
        assert_eq!(
            game.opponent_permanent_dealt_excess_damage(player),
            animated
        );
    }
}

const RED_MANA: Mana = [0, 0, 0, 1, 0, 0];
const PAINFUL_MANA: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::AddMana(ManaProduction::Fixed(RED_MANA)),
            Instruction::DamagePlayers(PlayerSet::Controller, 3),
        ],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
const REDIRECT: ReplacementSpec = ReplacementSpec::RedirectControllerDamageToEnchantedCreature;
const REDIRECTING_AURA: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Creature))),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, REDIRECT)],
    }],
    extras: &CardExtras {
        replacement_effects: &[REDIRECT],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn retained_mana_damage_preserves_the_settled_history_after_cast_rollback() {
    let land = named("Hidden Cataract");
    let aura = named("Pacifism");
    let _rules = fixture_rules::activate(&[(land, &PAINFUL_MANA), (aura, &REDIRECTING_AURA)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let producer = spawn(&mut game, player, land, Zone::Battlefield);
    let redirect = spawn(&mut game, player, aura, Zone::Battlefield);
    let recipient = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    game.state.objects[recipient as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
    game.state.objects[redirect as usize].attached_to = Some(game.object_ref(recipient));
    let spell = put(&mut game, player, "Shock", Zone::Hand);
    game.state.players[player.index()].mana = [0; 6];
    game.state.cast_rollback = Some(Box::new(cast_rollback::CastRollback::new(
        game.state.clone(),
        player,
        spell,
    )));
    act(&mut game, Action::AnnounceCast { card: spell });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(player.other()),
        },
    );
    act(
        &mut game,
        Action::ActivateMana {
            card: producer,
            ability: 0,
            counter_payment: Counters::default(),
            payment: [0; 6],
            production: RED_MANA,
        },
    );
    assert_eq!(game.object_view(recipient).damage, 3);
    assert_eq!(game.state.players[player.index()].life, 20);
    assert!(game.opponent_permanent_dealt_excess_damage(player));
    game.finish_cast_rollback(false);
    let choice = game.snapshot();
    for keep in [false, true] {
        game.restore(&choice).unwrap();
        let action = Action::ChooseManaRollback { keep };
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == action)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut game, action);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(game.opponent_permanent_dealt_excess_damage(player), keep);
        assert_eq!(game.object_view(recipient).damage, if keep { 3 } else { 0 });
    }
}
