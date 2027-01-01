//! Defender identity, resolving power comparisons and live spell characteristics.
use crate::support::*;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules, one},
        *,
    },
    engine::*,
};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn attackers(game: &mut Game) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
}

fn walker(game: &mut Game, controller: Player) -> ObjectRef {
    let id = put(
        game,
        controller,
        "Ajani, Caller of the Pride",
        Zone::Battlefield,
    );
    game.set_counters(id, Counters::of(CounterKind::Loyalty, 4));
    game.object_ref(id)
}

fn battle(game: &mut Game, controller: Player) -> ObjectRef {
    let id = put(game, controller, "@fixture/siege-front", Zone::Battlefield);
    game.set_counters(id, Counters::of(CounterKind::Defense, 6));
    let object = game.object_ref(id);
    game.set_battle_protector(object, controller.other());
    object
}

fn hand_cast(game: &Game, card: CardId) -> Option<Action> {
    game.legal_actions().into_iter().find(|action| {
        matches!(action, Action::Cast { card: id, .. }
            | Action::BeginCast { card: id, .. }
            | Action::AnnounceCast { card: id } if *id == card)
    })
}

#[test]
fn attacking_source_stops_only_its_defenders_casts_including_during_resolution() {
    const LOCK: CardRules = CardRules {
        effect: Effect::Creature(4, 4),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::AttackingSourceProhibitsDefenderCasting],
        }],
        ..CardRules::EMPTY
    };
    const DISCOVER: CardRules = CardRules {
        effect: Effect::Permanent,
        activated: &[ActivatedAbility::untargeted(
            ActivationCost::ZERO,
            &[Instruction::Discover(AmountValue::Fixed(2))],
        )],
        ..CardRules::EMPTY
    };
    let tool = Card::from_name("Short Bow").unwrap();
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &LOCK), (tool, &DISCOVER)]);
    for player in [P, Q] {
        let defender = player.other();
        let mut game = scenario(player);
        let source = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
        let other = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let own = put(&mut game, player, "Opt", Zone::Hand);
        let instant = put(&mut game, defender, "Opt", Zone::Hand);
        let flashback = Action::AnnounceFlashback {
            card: put(&mut game, defender, "Think Twice", Zone::Graveyard),
        };
        let found = put(&mut game, defender, "Opt", Zone::Library);
        let discovery = spawn(&mut game, defender, tool, Zone::Battlefield);
        let walker = walker(&mut game, defender);
        let battle = battle(&mut game, player);
        attackers(&mut game);

        let mut idle = game.clone();
        act(&mut idle, Action::Attack { card: other });
        act(&mut idle, Action::FinishAttackers);
        act(&mut idle, Action::Pass);
        let normal = hand_cast(&idle, instant).unwrap();
        assert!(idle.legal_actions().contains(&flashback));

        for attack in [
            Action::Attack { card: source },
            Action::AttackPlaneswalker {
                card: source,
                defender: walker,
            },
            Action::AttackBattle {
                card: source,
                defender: battle,
            },
        ] {
            let mut branch = game.clone();
            act(&mut branch, attack);
            act(&mut branch, Action::FinishAttackers);
            assert!(!branch.observe(player).casting_prohibited);
            assert!(hand_cast(&branch, own).is_some());
            act(&mut branch, Action::Pass);
            assert!(branch.observe(defender).casting_prohibited);
            assert!(hand_cast(&branch, instant).is_none());
            reject(&mut branch, normal.clone());
            reject(&mut branch, Action::AnnounceCast { card: instant });
            reject(&mut branch, flashback.clone());

            let mut suppressed = branch.clone();
            let exact = suppressed.object_ref(source);
            suppressed.remove_abilities_exact(
                &[exact],
                exact,
                defender,
                AnimationDuration::EndOfTurn,
            );
            assert!(!suppressed.observe(defender).casting_prohibited);
            assert!(suppressed.legal_actions().contains(&flashback));

            let mut removed = branch.clone();
            removed.move_object(source, Zone::Exile);
            assert!(hand_cast(&removed, instant).is_some());
            assert!(removed.legal_actions().contains(&flashback));

            act(
                &mut branch,
                Action::AnnounceActivate {
                    card: discovery,
                    ability: 0,
                    counter_payment: Counters::default(),
                },
            );
            if matches!(branch.state.pending, Pending::PayCosts { .. }) {
                pay(&mut branch);
            }
            passes(&mut branch);
            assert_eq!(
                branch.state.pending,
                Pending::ResolutionCasts { player: defender }
            );
            assert_eq!(
                branch
                    .legal_actions()
                    .into_iter()
                    .filter(|a| *a != Action::Concede)
                    .collect::<Vec<_>>(),
                [Action::FinishResolutionCasts]
            );
            act(&mut branch, Action::FinishResolutionCasts);
            assert_eq!(branch.object_view(found).zone, Zone::Hand);
        }
    }
}

#[test]
fn qualifying_counter_attack_binds_the_protector_and_rechecks_target_control() {
    const WATCH: CardRules = CardRules {
        effect: Effect::Creature(2, 3),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::ControlledCreatureAttacksWithCounter(CounterKind::PlusOne),
            targets: one(TargetRule::DEFENDING_CREATURE),
            program: &[Instruction::Tap(Subject::Targets)],
        }],
        ..CardRules::EMPTY
    };
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &WATCH)]);
    let mut game = scenario(P);
    let watcher = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    let attacker = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let other = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Aegis Turtle", Zone::Battlefield);
    let objective = battle(&mut game, P);
    game.add_counter(attacker, CounterKind::PlusOne, 1);
    game.add_counter(other, CounterKind::Charge, 1);
    attackers(&mut game);
    act(
        &mut game,
        Action::AttackBattle {
            card: attacker,
            defender: objective,
        },
    );
    act(&mut game, Action::Attack { card: other });
    act(&mut game, Action::FinishAttackers);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(watcher),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    assert_eq!(game.state.stack.len(), 1);
    let packet = &game.state.stack[0];
    assert_eq!(packet.event_player, Some(Q));
    assert_eq!(
        packet.event_object.as_ref().unwrap().object,
        game.object_ref(attacker)
    );
    game.move_object(objective.card, Zone::Exile);
    game.move_object(attacker, Zone::Graveyard);
    let mut stolen = game.clone();
    stolen.change_controller(stolen.object_ref(enemy), P);
    settle(&mut stolen);
    assert!(!stolen.object_view(enemy).tapped);
    settle(&mut game);
    assert!(game.object_view(enemy).tapped);
}

#[test]
fn each_attack_and_each_dragon_attack_keep_the_defender_after_the_walker_leaves() {
    const WATCH: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[
            TriggeredAbility::untargeted(
                TriggerCondition::ControlledCreatureAttacks,
                &[Instruction::LoseLife(
                    PlayerSet::EventPlayer,
                    AmountValue::Fixed(1),
                )],
            ),
            TriggeredAbility::untargeted(
                TriggerCondition::ControlledSubtypeAttacks {
                    subtype: "Dragon",
                    exclude: false,
                },
                &[Instruction::grow_group(
                    BattlefieldGroup::ControlledBy {
                        players: PlayerSet::EventPlayer,
                        kinds: CREATURE_KIND,
                    },
                    -1,
                    -1,
                )],
            ),
        ],
        ..CardRules::EMPTY
    };
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &WATCH)]);
    let mut game = scenario(Q);
    let watcher = spawn(&mut game, Q, Card::GrizzlyBears, Zone::Battlefield);
    let dragon = put(&mut game, Q, "Shivan Dragon", Zone::Battlefield);
    let other = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let objective = walker(&mut game, P);
    attackers(&mut game);
    act(
        &mut game,
        Action::AttackPlaneswalker {
            card: dragon,
            defender: objective,
        },
    );
    act(&mut game, Action::Attack { card: other });
    act(&mut game, Action::FinishAttackers);
    for _ in 0..3 {
        if !matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            break;
        }
        choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }));
    }
    assert_eq!(game.state.stack.len(), 3);
    let mut seen = Vec::new();
    for trigger in &game.state.stack {
        assert_eq!(trigger.event_player, Some(P));
        let StackKind::TriggeredAbility { ability } = trigger.kind else {
            panic!("expected an attack trigger")
        };
        seen.push((ability, trigger.event_object.as_ref().unwrap().object.card));
    }
    seen.sort_unstable();
    assert_eq!(seen, [(0, dragon), (0, other), (1, dragon)]);
    game.move_object(objective.card, Zone::Exile);
    game.move_object(dragon, Zone::Exile);
    settle(&mut game);
    assert_eq!(game.state.players[0].life, 18);
    assert_eq!(game.state.players[1].life, 20);
    assert_eq!(stats(&game, enemy), (2, 2));
    assert_eq!(stats(&game, watcher), (2, 2));
    assert_eq!(stats(&game, other), (2, 2));
}

#[test]
fn a_strict_signed_power_check_uses_resolution_and_exact_departure_values() {
    const BOUNCE: CardRules = CardRules {
        effect: Effect::Creature(2, 4),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: one(TargetRule::CREATURE),
            program: &[
                Instruction::IfLiveTarget {
                    predicate: LiveTargetPredicate::PowerLessThanSourcePower,
                    skip: 2,
                },
                Instruction::may(1),
                Instruction::RETURN_TO_HAND,
            ],
        }],
        ..CardRules::EMPTY
    };
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &BOUNCE)]);
    let mut game = scenario(P);
    let source = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    let target = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    attackers(&mut game);
    act(&mut game, Action::Attack { card: source });
    act(&mut game, Action::FinishAttackers);
    // The larger creature can be targeted before the comparison is evaluated.
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    for (power, opposing, blink, eligible) in [
        (2, 3, false, false),
        (2, 2, false, false),
        (2, 1, false, true),
        (0, -1, false, true),
        (-2, -1, true, false),
        (-2, -2, true, false),
        (-2, -3, true, true),
    ] {
        let mut branch = game.clone();
        branch.state.objects[source as usize].growth.power = power - 2;
        branch.state.objects[target as usize].growth.power = opposing - 3;
        if blink {
            branch.move_object(source, Zone::Exile);
            branch.move_object(source, Zone::Battlefield);
            assert_eq!(stats(&branch, source).0, 2);
        }
        if !eligible {
            settle(&mut branch);
            assert!(branch.on_battlefield(target));
            continue;
        }
        passes(&mut branch);
        let mut declined = branch.clone();
        act(&mut declined, Action::ChooseOptional { accept: false });
        settle(&mut declined);
        assert!(declined.on_battlefield(target));
        act(&mut branch, Action::ChooseOptional { accept: true });
        settle(&mut branch);
        assert_eq!(branch.object_view(target).zone, Zone::Hand);
    }
}

#[test]
fn self_timing_uses_any_matching_controlled_permanent_without_granting_flash() {
    const TIMING: CardRules = CardRules {
        effect: Effect::Creature(4, 4),
        extras: &CardExtras {
            self_cast_timing: Some(SelfCastTiming::ControlPermanentColors(2 | 16)),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let _fixture = fixture_rules::activate(&[(Card::HillGiant, &TIMING)]);
    let mut game = scenario(P);
    let spell = spawn(&mut game, P, Card::HillGiant, Zone::Hand);
    assert!(hand_cast(&game, spell).is_some());
    game.state.active = Q;
    game.state.step = Step::Upkeep;
    put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    put(&mut game, P, "Aegis Turtle", Zone::Hand);
    let relic = put(&mut game, P, "Mind Stone", Zone::Battlefield);
    reject(&mut game, Action::AnnounceCast { card: spell });
    for mask in [2, 16, 2 | 8] {
        let mut branch = game.clone();
        branch.set_color_effects(&[relic], mask, AnimationDuration::EndOfTurn);
        let legal = hand_cast(&branch, spell).unwrap();
        let mut changed = branch.clone();
        changed.set_color_effects(&[relic], 8, AnimationDuration::EndOfTurn);
        reject(&mut changed, legal.clone());
        let mut stolen = branch.clone();
        stolen.change_controller(stolen.object_ref(relic), Q);
        reject(&mut stolen, legal);
        cast(&mut branch, spell, None);
        assert!(!branch.keywords(spell).contains(Keywords::FLASH));
        branch.move_object(relic, Zone::Exile);
        settle(&mut branch);
        assert!(branch.on_battlefield(spell));
    }
}

#[test]
fn multicolored_spell_target_uses_effective_stack_colors_at_both_checks() {
    const COUNTER: CardRules = CardRules {
        effect: Effect::Spell(one(TargetRule::MulticoloredSpell), &[Instruction::Counter]),
        ..CardRules::EMPTY
    };
    const ABILITY: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        activated: &[ActivatedAbility::untargeted(
            ActivationCost::ZERO,
            &[Instruction::gain_life(1)],
        )],
        ..CardRules::EMPTY
    };
    let counter = Card::from_name("Counterspell").unwrap();
    let gold = Card::from_name("Goblin Electromancer").unwrap();
    let _fixture = fixture_rules::activate(&[(counter, &COUNTER), (gold, &ABILITY)]);
    for (name, legal) in [
        ("Mind Stone", false),
        ("Grizzly Bears", false),
        ("Goblin Electromancer", true),
    ] {
        let mut game = scenario(P);
        let spell = put(&mut game, P, name, Zone::Hand);
        let answer = spawn(&mut game, Q, counter, Zone::Hand);
        cast(&mut game, spell, None);
        act(&mut game, Action::Pass);
        if !legal {
            reject(&mut game, Action::AnnounceCast { card: answer });
            game.set_color_effects(&[spell], 2 | 8, AnimationDuration::EndOfTurn);
        }
        cast(&mut game, answer, Some(Target::Spell(spell)));
        let mut changed = game.clone();
        changed.set_color_effects(&[spell], 2, AnimationDuration::EndOfTurn);
        settle(&mut changed);
        assert!(changed.on_battlefield(spell));
        settle(&mut game);
        assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    }
    let mut game = scenario(P);
    let source = spawn(&mut game, P, gold, Zone::Battlefield);
    let answer = spawn(&mut game, Q, counter, Zone::Hand);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    act(&mut game, Action::Pass);
    reject(&mut game, Action::AnnounceCast { card: answer });
    settle(&mut game);
    assert_eq!(game.state.players[0].life, 21);
}

#[test]
fn hinata_can_fund_three_optional_targets_despite_one_shared_siege_tax() {
    const SIEGE: CardRules = CardRules {
        effect: Effect::Permanent,
        extras: &CardExtras {
            entry_choice: Some(EntryChoiceKind::NamedModes(&["Khans", "Dragons"])),
            ..CardExtras::EMPTY
        },
        static_groups: &[StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::EntryMode(1),
                StaticAbilityFragment::OpponentSpellTargetingControllerOrPermanentTax(2),
            ],
        }],
        ..CardRules::EMPTY
    };
    // The provider is itself one of the only three possible enchantment targets.
    let provider = Card::from_name("Glorious Anthem").unwrap();
    let _fixture = fixture_rules::activate(&[(provider, &SIEGE)]);
    let mut game = scenario(P);
    put(&mut game, P, "Hinata, Dawn-Crowned", Zone::Battlefield);
    let siege = spawn(&mut game, Q, provider, Zone::Battlefield);
    game.set_entry_value(game.object_ref(siege), EntryChoiceValue::NamedMode(1));
    let a = put(&mut game, Q, "Doubling Season", Zone::Battlefield);
    let b = put(&mut game, Q, "Doubling Season", Zone::Battlefield);
    let card = put(&mut game, P, "Barrier Breach", Zone::Hand);
    let begin = Action::AnnounceCast { card };
    game.state.players[0].mana = [0, 0, 0, 0, 1, 0];
    reject(&mut game, begin.clone());
    // Zero through two targets all cost more than 1G. The complete set costs
    // 2G plus the one-time 2, reduced by 3 distinct targets to exactly 1G.
    game.state.players[0].mana[5] = 1;
    let slot = game
        .legal_actions()
        .iter()
        .position(|a| a == &begin)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(P, indexed.revision(), slot).unwrap();
    act(&mut game, begin);
    assert_eq!(game.snapshot(), indexed.snapshot());
    for order in [[siege, a, b], [a, b, siege]] {
        let mut branch = game.clone();
        for id in order {
            reject(&mut branch, Action::FinishTargets);
            act(
                &mut branch,
                Action::ChooseTarget {
                    target: Target::Card(id),
                },
            );
        }
        pay(&mut branch);
        assert_eq!(branch.state.players[0].mana, [0; 6]);
        settle(&mut branch);
        assert_eq!(branch.object_view(card).zone, Zone::Graveyard);
        for id in order {
            assert_eq!(branch.object_view(id).zone, Zone::Exile);
        }
    }
}
