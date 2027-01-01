//! Intervening conditions, per-object triggers and paid event information.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

fn order(game: &mut Game) {
    for _ in 0..12 {
        if !matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            return;
        }
        choose(game, |action| matches!(action, Action::PutTrigger { .. }));
    }
    panic!("unexpected trigger count");
}

fn start_attack(game: &mut Game) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
}

#[test]
fn opposing_life_loss_last_turn_includes_payments_even_if_regained() {
    const WATCH: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::OpponentLostLifeLastTurn,
                event: &TriggerCondition::EACH_UPKEEP,
            },
            &[Instruction::gain_life(1)],
        )],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &WATCH)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        for who in [p, p.other()] {
            spawn(&mut g, who, Card::GrizzlyBears, Zone::Battlefield);
        }
        let vampire = put(&mut g, p, "Shadowcloak Vampire", Zone::Battlefield);
        act(
            &mut g,
            Action::AnnounceActivate {
                card: vampire,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        if matches!(g.state.pending, Pending::PayCosts { .. }) {
            pay(&mut g);
        }
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].life, 18);
        g.gain_life(p, 2);
        for _ in 0..2 {
            g.begin_step(Step::End);
            g.give_priority();
            act(&mut g, Action::Pass);
            act(&mut g, Action::Pass);
            assert_eq!(g.state.step, Step::Upkeep);
            settle(&mut g);
            assert_eq!(g.state.players[p.index()].life, 20);
            assert_eq!(g.state.players[p.other().index()].life, 21);
        }
    }
}

#[test]
fn greatest_power_must_be_exclusively_controlled_at_both_checks() {
    const WATCH: CardRules = CardRules {
        effect: Effect::Permanent,
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::ControlsAllGreatestPowerCreatures,
                event: &TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            },
            &[Instruction::gain_life(2)],
        )],
        ..CardRules::EMPTY
    };
    let fixture = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(fixture, &WATCH)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        spawn(&mut g, p, fixture, Zone::Battlefield);
        for _ in 0..2 {
            put(&mut g, p, "Hill Giant", Zone::Battlefield);
        }
        let opposing = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
        let mut tied = g.clone();
        tied.add_counter(opposing, CounterKind::PlusOne, 1);
        for board in [&mut tied, &mut g] {
            board.begin_step(Step::BeginCombat);
            board.give_priority();
            board.prepare_triggers();
        }
        assert!(tied.state.stack.is_empty());
        assert_eq!(g.state.stack.len(), 1);
        let mut interrupted = g.clone();
        interrupted.add_counter(opposing, CounterKind::PlusOne, 1);
        settle(&mut interrupted);
        settle(&mut g);
        assert_eq!(interrupted.state.players[p.index()].life, 20);
        assert_eq!(g.state.players[p.index()].life, 22);
    }
}

#[test]
fn defending_player_subtype_checks_include_noncreature_kindred_and_use_live_flying() {
    const ATTACKER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::SelfAttacksUnlessDefenderControlsSubtypes(&["Goblin"]),
            &[Instruction::damage_group(
                BattlefieldGroup::ControlledCreaturesWithoutKeyword {
                    players: PlayerSet::EventPlayer,
                    keyword: Keywords::FLYING,
                },
                AmountValue::Fixed(2),
            )],
        )],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &ATTACKER)]);
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    let card = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    let ground = put(&mut g, q, "Hill Giant", Zone::Battlefield);
    let flyer = put(&mut g, q, "Air Elemental", Zone::Battlefield);
    let kindred = put(&mut g, p, "Boggart Mischief", Zone::Battlefield);
    assert!(!g.is_creature(kindred) && g.has_subtype(kindred, "Goblin"));
    let mut blocked = g.clone();
    blocked.record_control(blocked.object_ref(kindred), q, None);
    for board in [&mut g, &mut blocked] {
        start_attack(board);
        act(board, Action::Attack { card });
        act(board, Action::FinishAttackers);
    }
    assert!(blocked.state.stack.is_empty());
    assert_eq!(g.state.stack.len(), 1);
    let mut interrupted = g.clone();
    interrupted.record_control(interrupted.object_ref(kindred), q, None);
    settle(&mut interrupted);
    assert_eq!(interrupted.object_view(ground).damage, 0);
    settle(&mut g);
    assert_eq!(g.object_view(card).damage, 0);
    assert_eq!(g.object_view(flyer).damage, 0);
    assert_eq!(g.object_view(ground).damage, 2);
}

#[test]
fn emblem_counts_only_player_attacks_and_ground_defense_includes_walkers() {
    const EMBLEM: Card = Card::from_catalogue_id(5338);
    const REWARD: CardRules = CardRules {
        effect: Effect::Emblem,
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::EachCreatureAttacksYou,
            &[
                Instruction::grow(Subject::Entering, 5, 5),
                Instruction::GrantKeywords {
                    subject: Subject::Entering,
                    keywords: Keywords::TRAMPLE,
                },
            ],
        )],
        ..CardRules::EMPTY
    };
    const DEFENSE: CardRules = CardRules {
        effect: Effect::Permanent,
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::NonflyingCreatureAttacksYouOrPlaneswalker,
            &[Instruction::DamageToEventObject {
                amount: AmountValue::Fixed(1),
                remember_subtype: None,
            }],
        )],
        ..CardRules::EMPTY
    };
    let fixture = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(fixture, &DEFENSE), (EMBLEM, &REWARD)]);
    for p in [Player::P0, Player::P1] {
        let q = p.other();
        let mut g = scenario(p);
        g.create_emblem(q, EMBLEM);
        spawn(&mut g, q, fixture, Zone::Battlefield);
        let ground = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let flyer = put(&mut g, p, "Air Elemental", Zone::Battlefield);
        let other = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let siege = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let walker = put(&mut g, q, "Ajani, Caller of the Pride", Zone::Battlefield);
        g.set_counters(walker, Counters::of(CounterKind::Loyalty, 4));
        let battle = put(&mut g, p, "@fixture/siege-front", Zone::Battlefield);
        g.set_counters(battle, Counters::of(CounterKind::Defense, 6));
        let defender = g.object_ref(battle);
        g.set_battle_protector(defender, q);
        start_attack(&mut g);
        act(&mut g, Action::Attack { card: ground });
        act(&mut g, Action::Attack { card: flyer });
        act(
            &mut g,
            Action::AttackBattle {
                card: siege,
                defender,
            },
        );
        let defender = g.object_ref(walker);
        act(
            &mut g,
            Action::AttackPlaneswalker {
                card: other,
                defender,
            },
        );
        act(&mut g, Action::FinishAttackers);
        order(&mut g);
        assert_eq!(g.state.stack.len(), 4);
        let mut stale = g.clone();
        stale.move_object(ground, Zone::Exile);
        stale.move_object(ground, Zone::Battlefield);
        settle(&mut stale);
        assert_eq!(stats(&stale, ground), (3, 3));
        assert_eq!(stale.object_view(ground).damage, 0);
        settle(&mut g);
        assert_eq!(stats(&g, ground), (8, 8));
        assert_eq!(stats(&g, flyer), (9, 9));
        assert_eq!(stats(&g, other), (2, 2));
        assert_eq!(stats(&g, siege), (2, 2));
        assert_eq!(
            [ground, flyer, other, siege].map(|id| g.object_view(id).damage),
            [1, 0, 1, 0]
        );
        assert!(g.keywords(flyer).contains(Keywords::TRAMPLE));
        assert!(!g.keywords(other).contains(Keywords::TRAMPLE));
    }
}

const RALLY: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OtherControlledSubtypeAttacksEachCombat("Goblin")],
    }],
    ..CardRules::EMPTY
};

#[test]
fn other_subtype_attack_requirements_exclude_each_provider_only_from_its_own_rule() {
    let provider = Card::from_name("Goblin Piker").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &RALLY)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let first = spawn(&mut g, p, provider, Zone::Battlefield);
        let ally = put(&mut g, p, "Goblin Assailant", Zone::Battlefield);
        let other = put(&mut g, p.other(), "Goblin Assailant", Zone::Battlefield);
        put(&mut g, p, "Hill Giant", Zone::Battlefield);
        assert!(!g.attacks_each_combat(first));
        assert!(g.attacks_each_combat(ally));
        assert!(!g.attacks_each_combat(other));
        let mut moved = g.clone();
        moved.record_control(moved.object_ref(first), p.other(), None);
        assert!(moved.attacks_each_combat(other));
        assert!(!moved.attacks_each_combat(ally));
        let mut single = g.clone();
        start_attack(&mut single);
        reject(&mut single, Action::FinishAttackers);
        act(&mut single, Action::Attack { card: ally });
        act(&mut single, Action::FinishAttackers);

        let second = spawn(&mut g, p, provider, Zone::Battlefield);
        let mut blanked = g.clone();
        let object = blanked.object_ref(first);
        blanked.remove_abilities_exact(&[object], object, p, AnimationDuration::EndOfTurn);
        assert!(blanked.attacks_each_combat(first));
        assert!(!blanked.attacks_each_combat(second));
        start_attack(&mut g);
        for card in [ally, first, second] {
            reject(&mut g, Action::FinishAttackers);
            act(&mut g, Action::Attack { card });
        }
        act(&mut g, Action::FinishAttackers);
    }
}

#[test]
fn subtype_attack_requirements_share_providers_across_the_declaration() {
    let provider = Card::from_name("Goblin Piker").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &RALLY)]);
    let p = Player::P0;
    for n in [40, 171] {
        for copies in [1, n] {
            let mut g = scenario(p);
            let attackers: Vec<_> = (0..n)
                .map(|i| {
                    if i < copies {
                        spawn(&mut g, p, provider, Zone::Battlefield)
                    } else {
                        put(&mut g, p, "Goblin Assailant", Zone::Battlefield)
                    }
                })
                .collect();
            start_attack(&mut g);
            Game::limit_next_legality_check(200 * g.state.objects.len());
            g.check_work(|| {
                ability_evaluation::during_visit(&g, || {
                    for (i, &id) in attackers.iter().enumerate() {
                        assert_eq!(g.attacks_each_combat(id), copies > 1 || i > 0);
                    }
                })
            })
            .expect("bounded activation of static requirement groups");
        }
    }
}

const ZOMBIE: Card = Card::from_catalogue_id(5258);

#[test]
fn paid_discard_subtype_uses_known_predeparture_types_and_survives_restore() {
    const REWARD: CardRules = CardRules {
        effect: Effect::Permanent,
        activated: &[ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::Discard,
                    filter: SacrificeFilter::CREATURE,
                }),
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
            },
            &[
                Instruction::draw(1),
                Instruction::IfPaidDiscardWasSubtype {
                    subtype: "Zombie",
                    skip: 1,
                },
                Instruction::create_tapped_tokens(ZOMBIE, 1),
            ],
        )],
        ..CardRules::EMPTY
    };
    let provider = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &REWARD)]);
    let p = Player::P1;
    let q = p.other();
    for (name, nexus, redirect, expected) in [
        ("Walking Corpse", false, false, 1),
        ("Universal Automaton", false, true, 1),
        ("Goblin Assailant", true, false, 1),
        ("Goblin Assailant", false, false, 0),
    ] {
        let mut g = scenario(p);
        let card = spawn(&mut g, p, provider, Zone::Battlefield);
        let nexus = nexus.then(|| put(&mut g, p, "Maskwood Nexus", Zone::Battlefield));
        if redirect {
            put(&mut g, q, "Rest in Peace", Zone::Battlefield);
        }
        let land = put(&mut g, p, "Forest", Zone::Hand);
        let opposing = put(&mut g, q, name, Zone::Hand);
        let activate = Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        };
        reject(&mut g, activate.clone());
        let selected = put(&mut g, p, name, Zone::Hand);
        put(&mut g, p, "Bear Cub", Zone::Hand);
        act(&mut g, activate);
        for illegal in [opposing, land] {
            let object = g.object_ref(illegal);
            reject(&mut g, Action::ChooseAdditionalCost { object });
        }
        let choose = Action::ChooseAdditionalCost {
            object: g.object_ref(selected),
        };
        let index = g
            .legal_actions()
            .iter()
            .position(|action| *action == choose)
            .unwrap();
        let revision = g.revision();
        let mut indexed = g.clone();
        act(&mut g, choose);
        indexed.apply_index(p, revision, index).unwrap();
        assert_eq!(indexed.snapshot(), g.snapshot());
        assert!(g.observe(q).additional_cost.is_none());
        assert!(g.observe(q).objects.iter().all(|view| view.id != selected));
        pay(&mut g);
        assert_eq!(
            g.object_view(selected).zone,
            if redirect {
                Zone::Exile
            } else {
                Zone::Graveyard
            }
        );
        let paid = g.snapshot();
        if let Some(id) = nexus {
            g.move_object(id, Zone::Exile);
        }
        g.move_object(card, Zone::Exile);
        g.move_object(selected, Zone::Hand);
        settle(&mut g);
        assert_eq!(g.controlled_token_ids(p).count(), expected, "{name}");
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
        g.restore(&paid).unwrap();
        settle(&mut g);
        assert_eq!(g.controlled_token_ids(p).count(), expected);
        assert!(g.controlled_token_ids(p).all(|id| {
            let token = g.object_view(id);
            token.tapped && token.card == ZOMBIE
        }));
    }
}

#[test]
fn opposing_discards_queue_each_matching_condition_per_card() {
    const WATCH: CardRules = CardRules {
        effect: Effect::Permanent,
        triggers: &[
            TriggeredAbility::untargeted(
                TriggerCondition::DiscardedKinds {
                    relation: CastRelation::Opponent,
                    kinds: CREATURE_KIND,
                },
                &[Instruction::create_tokens(ZOMBIE, 1)],
            ),
            TriggeredAbility::untargeted(
                TriggerCondition::DiscardedKinds {
                    relation: CastRelation::Opponent,
                    kinds: LAND_KIND,
                },
                &[Instruction::AddMana(ManaProduction::Fixed([
                    0, 0, 2, 0, 0, 0,
                ]))],
            ),
            TriggeredAbility::untargeted(
                TriggerCondition::DiscardedExcludingKinds {
                    relation: CastRelation::Opponent,
                    excluded: CREATURE_KIND | LAND_KIND,
                },
                &[Instruction::draw(1)],
            ),
        ],
        ..CardRules::EMPTY
    };
    let provider = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &WATCH)]);
    for p in [Player::P0, Player::P1] {
        let q = p.other();
        let mut g = scenario(q);
        spawn(&mut g, p, provider, Zone::Battlefield);
        let spell = put(&mut g, q, "Shock", Zone::Hand);
        let second = put(&mut g, q, "Opt", Zone::Hand);
        let ally = put(&mut g, p, "Shock", Zone::Hand);
        let land = put(&mut g, q, "Forest", Zone::Hand);
        g.set_copy_recipe(
            g.object_ref(land),
            CopyRecipe::new(Card::Forest).with_exceptions(CopyExceptions {
                add_card_types: CREATURE_KIND,
                ..CopyExceptions::NONE
            }),
        );
        assert_eq!(g.current_kinds(land) & 3, 3);
        let mana = g.state.players[p.index()].mana[2];
        g.discard_batch(&[spell, second, ally, land], None);
        assert_eq!(g.state.pending_triggers.len(), 4);
        assert!(
            g.state
                .pending_triggers
                .iter()
                .all(|trigger| trigger.discard_event.unwrap().amount == 1)
        );
        g.prepare_triggers();
        order(&mut g);
        assert_eq!(g.state.stack.len(), 4);
        assert_eq!(g.state.players[p.index()].mana[2], mana);
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
        assert_eq!(g.controlled_token_ids(p).count(), 1);
        assert_eq!(g.state.players[p.index()].mana[2], mana + 2);

        let picker = put(&mut g, q, "Goblin Picker", Zone::Battlefield);
        let discarded = put(&mut g, q, "Shock", Zone::Hand);
        act(
            &mut g,
            Action::AnnounceActivate {
                card: picker,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        let object = g.object_ref(discarded);
        act(&mut g, Action::ChooseAdditionalCost { object });
        pay(&mut g);
        assert_eq!(g.state.stack.len(), 2);
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 3);
        assert_eq!(g.state.players[q.index()].cards_drawn_this_turn, 1);
    }
}

#[test]
fn opponent_graveyard_arrivals_use_destination_owner_and_surviving_observers() {
    const WATCH: CardRules = CardRules {
        effect: Effect::Permanent,
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::CreatureCardEntersOpponentGraveyard,
            &[Instruction::gain_life(1)],
        )],
        ..CardRules::EMPTY
    };
    let provider = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &WATCH)]);
    for p in [Player::P0, Player::P1] {
        let q = p.other();
        let mut g = scenario(p);
        let source = spawn(&mut g, p, provider, Zone::Battlefield);
        for name in ["Hill Giant", "Shock", "Bear Cub"] {
            put(&mut g, q, name, Zone::Library);
        }
        let mut redirected = g.clone();
        put(&mut redirected, p, "Rest in Peace", Zone::Battlefield);
        redirected.mill_without_resolution_results(q, 3);
        assert!(redirected.state.pending_triggers.is_empty());
        g.mill_without_resolution_results(q, 3);
        assert_eq!(g.state.pending_triggers.len(), 2);
        g.prepare_triggers();
        order(&mut g);
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].life, 22);
        let stolen = put(&mut g, q, "Hill Giant", Zone::Battlefield);
        let donated = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        g.record_control(g.object_ref(stolen), p, None);
        g.record_control(g.object_ref(donated), q, None);
        g.create_tokens(q, ZOMBIE, 1, false);
        let token = g.controlled_token_ids(q).next().unwrap();
        for lose_source in [true, false] {
            let mut branch = g.clone();
            let mut batch = vec![stolen, donated, token];
            if lose_source {
                batch.push(source);
            }
            let sources = branch.death_trigger_sources();
            let events = branch.move_objects_raw(&batch, Zone::Graveyard);
            branch.finish_zone_events(&events, &sources);
            assert_eq!(
                branch.state.pending_triggers.len(),
                usize::from(!lose_source)
            );
            branch.prepare_triggers();
            settle(&mut branch);
            assert_eq!(
                branch.state.players[p.index()].life,
                if lose_source { 22 } else { 23 }
            );
        }
    }
}

#[test]
fn aura_recipient_observes_hostile_attachments_moves_and_new_control() {
    const BEARER: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::AuraAttachesToSource,
            &[Instruction::gain_life(1)],
        )],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &BEARER)]);
    for p in [Player::P0, Player::P1] {
        let q = p.other();
        let mut g = scenario(p);
        let recipient = put(&mut g, q, "Hill Giant", Zone::Battlefield);
        let bystander = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let bearer = g.object_ref(recipient);
        let equipment = put(&mut g, q, "Short Bow", Zone::Battlefield);
        assert!(g.attach_equipment(g.object_ref(equipment), bearer));
        assert!(g.state.pending_triggers.is_empty());
        for (aura, controller) in [
            ("Pacifism", Some(q)),
            ("Confiscate", Some(p)),
            ("Frogify", None),
        ] {
            let mut branch = g.clone();
            let card = put(&mut branch, p, aura, Zone::Hand);
            cast(&mut branch, card, Some(Target::Card(recipient)));
            act(&mut branch, Action::Pass);
            act(&mut branch, Action::Pass);
            if let Some(controller) = controller {
                let packet = branch.state.stack.last().unwrap();
                assert_eq!(packet.controller, controller);
                assert_eq!(packet.source.unwrap().object, bearer);
                let event = packet.attachment_trigger.as_ref().unwrap();
                assert_eq!(event.grantor, branch.object_ref(card));
                assert_eq!(event.recipient, bearer);
                branch.move_object(card, Zone::Exile);
                settle(&mut branch);
                assert_eq!(branch.state.players[controller.index()].life, 21);
                assert_eq!(branch.state.players[controller.other().index()].life, 20);
            } else {
                assert!(branch.state.stack.is_empty());
                assert!(branch.state.pending_triggers.is_empty());
            }
        }
        let card = put(&mut g, p, "Pacifism", Zone::Hand);
        cast(&mut g, card, Some(Target::Card(bystander)));
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].life, 21);
        let aura = g.object_ref(card);
        g.move_exact_source_aura(aura, bearer);
        g.move_exact_source_aura(aura, bearer);
        assert_eq!(g.state.pending_triggers.len(), 1);
        g.prepare_triggers();
        settle(&mut g);
        assert_eq!(g.state.players[q.index()].life, 21);
    }
}
