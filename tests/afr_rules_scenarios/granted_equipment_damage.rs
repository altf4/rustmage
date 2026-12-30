use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

mod limits;

const GRANT: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost {
        generic: 1,
        mana_component: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::GrantSourceTriggerUntilEndOfTurn(0)],
    sorcery: false,
    exhaust: false,
    once_per_turn: false,
    cycling: false,
};
const EQUIP: ActivatedAbility = ActivatedAbility {
    targets: TargetPlan::Single(TargetSpec::one(TargetRule::YOUR_CREATURE)),
    program: &[Instruction::Equip(EquipMode::Standard)],
    sorcery: true,
    ..GRANT
};
const ATTACHED: TriggerCondition = TriggerCondition::ATTACHED_COMBAT_DAMAGE_TO_PLAYER;
const LOSS: TriggeredAbility = TriggeredAbility {
    condition: TriggerCondition::Granted(&ATTACHED),
    targets: TargetPlan::NONE,
    program: &[Instruction::LoseGame(PlayerSet::DamagedPlayer)],
};
const GEAR: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[GRANT, EQUIP],
    triggers: &[LOSS],
    ..CardRules::EMPTY
};
const PRINTED: CardRules = CardRules {
    activated: &[EQUIP],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ATTACHED_COMBAT_DAMAGE_TO_PLAYER,
        ..LOSS
    }],
    ..GEAR
};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn compare_action(game: &mut Game, action: Action) {
    let player = game.actor().unwrap();
    let view = game.observe(player);
    let index = view.actions.iter().position(|a| *a == action).unwrap();
    let snapshot = game.snapshot();
    let mut indexed = game.clone();
    indexed.apply_index(player, view.revision, index).unwrap();
    let wire = serde_json::to_value(&view.actions[index]).unwrap();
    game.apply(player, serde_json::from_value(wire).unwrap())
        .unwrap();
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&snapshot).unwrap();
    assert_eq!(
        indexed.apply_index(player, view.revision, index),
        Err(Error::StaleRevision)
    );
    act(&mut indexed, action);
    assert_eq!(indexed.snapshot(), game.snapshot());
}

fn activate(game: &mut Game, card: CardId, ability: u16, target: Option<CardId>) {
    announce_activation(game, card, ability, target);
    settle(game);
}

fn announce_activation(game: &mut Game, card: CardId, ability: u16, target: Option<CardId>) {
    if game.actor() != Some(game.object_view(card).controller) {
        act(game, Action::Pass);
    }
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    if let Some(id) = target {
        act(
            game,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    if game
        .legal_actions()
        .iter()
        .any(|a| matches!(a, Action::PayCosts { .. }))
    {
        pay(game);
    }
}

fn combat(game: &mut Game, attackers: &[CardId], block: Option<(CardId, CardId)>) {
    for _ in 0..8 {
        if game.state.pending == Pending::Attackers {
            break;
        }
        act(game, Action::Pass);
    }
    assert_eq!(game.state.pending, Pending::Attackers);
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
    passes(game);
    if let Some((blocker, attacker)) = block {
        act(game, Action::Block { blocker, attacker });
    }
    act(game, Action::FinishBlockers);
    act(game, Action::Pass);
    compare_action(game, Action::Pass);
    for _ in 0..4 {
        if !matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            break;
        }
        choose(game, |a| matches!(a, Action::PutTrigger { .. }));
    }
    assert_eq!(game.observe(game.state.active).step, Step::CombatDamage);
}

#[test]
fn combat_damage_to_a_player_identifies_the_same_dealer_on_the_creature_and_its_equipment() {
    let player = Player::P0;
    for (creature, equipment, amount) in [
        ("Bloodcrazed Neonate", "Goldvein Pick", 3),
        ("Stromkirk Noble", "Prying Blade", 2),
    ] {
        let mut game = scenario(player);
        let bearer = put(&mut game, player, creature, Zone::Battlefield);
        let gear = put(&mut game, player, equipment, Zone::Battlefield);
        activate(&mut game, gear, 0, Some(bearer));
        combat(&mut game, &[bearer], None);
        let dealer = game.object_ref(bearer);
        for viewer in [player, player.other()] {
            let view = game.observe(viewer);
            assert_eq!(view.stack.len(), 2);
            for object in [dealer, game.object_ref(gear)] {
                let packet = view
                    .stack
                    .iter()
                    .find(|item| item.source().unwrap().object == object)
                    .unwrap();
                assert_eq!(
                    packet.damage_event,
                    Some(DamageTriggerView {
                        dealer: Some(dealer),
                        player: player.other(),
                        amount,
                        combat: true
                    })
                );
                assert_eq!(
                    packet.creature_combat_event.as_deref(),
                    Some(&CreatureCombatEventView { dealer, amount })
                );
                assert_eq!(packet.event_player, Some(player.other()));
            }
        }
        settle(&mut game);
        assert_eq!(game.counter_count(bearer, CounterKind::PlusOne), 1);
        assert_eq!(
            game.state
                .objects
                .iter()
                .enumerate()
                .filter(|(id, object)| object.zone == Zone::Battlefield
                    && object.controller == player
                    && object.is_token()
                    && game.has_subtype(*id as CardId, "Treasure"))
                .count(),
            1
        );
    }
}

#[test]
fn each_resolved_grant_observes_the_current_bearer_and_remembers_the_player_even_if_the_equipment_leaves()
 {
    let gear = Card::from_name("Short Bow").unwrap();
    let _fixture = fixture_rules::activate(&[(gear, &GEAR)]);
    for attacker in [Player::P0, Player::P1] {
        let defending = attacker.other();
        let mut root = scenario(attacker);
        let bearer = spawn(&mut root, attacker, Card::GrizzlyBears, Zone::Battlefield);
        let equipment = spawn(&mut root, attacker, gear, Zone::Battlefield);
        activate(&mut root, equipment, 1, Some(bearer));
        let answer = put(&mut root, attacker, "Disenchant", Zone::Hand);
        let source = root.object_ref(equipment);
        let dealer = root.object_ref(bearer);
        for controller in [attacker, defending] {
            let mut base = root.clone();
            if controller != attacker {
                base.record_control(source, controller, None);
            }
            for copies in 0..=2 {
                let mut game = base.clone();
                for _ in 0..copies {
                    activate(&mut game, equipment, 0, None);
                }
                combat(&mut game, &[bearer], None);
                let expected = DamageTriggerView {
                    dealer: Some(dealer),
                    player: defending,
                    amount: 2,
                    combat: true,
                };
                for viewer in [attacker, defending] {
                    let public = game.observe(viewer);
                    assert_eq!(public.stack.len(), copies);
                    assert_eq!(public.players[defending.index()].life, 18);
                    let mut origins = std::collections::BTreeSet::new();
                    for packet in &public.stack {
                        assert_eq!(packet.source().unwrap().object, source);
                        assert_eq!(packet.controller, controller);
                        assert_eq!(packet.damage_event, Some(expected));
                        let grant = packet.attachment_trigger.as_deref().unwrap();
                        assert_eq!((grant.recipient, grant.grantor), (source, source));
                        assert!(origins.insert(grant.origin.unwrap()));
                    }
                }
                if copies == 0 {
                    assert!(game.outcome().is_none());
                    continue;
                }
                // The attacker pays for a real response during combat.
                game.state.players[attacker.index()].mana = [1, 0, 0, 0, 0, 1];
                cast(&mut game, answer, Some(Target::Card(equipment)));
                passes(&mut game);
                assert_eq!(game.object_view(equipment).zone, Zone::Graveyard);
                assert_eq!(
                    game.observe(defending).stack.last().unwrap().damage_event,
                    Some(expected)
                );
                act(&mut game, Action::Pass);
                compare_action(&mut game, Action::Pass);
                assert_eq!(game.outcome(), Some(Outcome::Winner(attacker)));
            }
        }
    }
}

#[test]
fn a_grant_moves_with_the_equipment_and_ignores_a_former_bearer_noncombat_damage_and_blocked_hits()
{
    let gear = Card::from_name("Short Bow").unwrap();
    let _fixture = fixture_rules::activate(&[(gear, &GEAR)]);
    let player = Player::P1;
    let defending = player.other();
    let mut root = scenario(player);
    let equipment = spawn(&mut root, player, gear, Zone::Battlefield);
    let first = put(&mut root, player, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut root, player, "Hill Giant", Zone::Battlefield);
    let blocker = put(&mut root, defending, "Hill Giant", Zone::Battlefield);
    let pinger = put(&mut root, player, "Thermo-Alchemist", Zone::Battlefield);
    let bounce = put(&mut root, player, "Unsummon", Zone::Hand);
    activate(&mut root, equipment, 1, Some(pinger));
    activate(&mut root, equipment, 0, None);
    activate(&mut root, pinger, 0, None);
    assert!(root.outcome().is_none());
    assert_eq!(root.observe(player).players[defending.index()].life, 19);
    activate(&mut root, equipment, 1, Some(first));
    activate(&mut root, equipment, 1, Some(second));
    let mut blocked = root.clone();
    combat(&mut blocked, &[first, second], Some((blocker, second)));
    assert!(blocked.observe(player).stack.is_empty());
    assert_eq!(blocked.object_view(blocker).zone, Zone::Graveyard);
    assert_eq!(blocked.observe(player).players[defending.index()].life, 17);
    let mut detached = root.clone();
    cast(&mut detached, bounce, Some(Target::Card(second)));
    settle(&mut detached);
    assert!(detached.object_view(equipment).attached_to.is_none());
    combat(&mut detached, &[first], None);
    assert!(detached.observe(player).stack.is_empty());
    let new_dealer = root.object_ref(second);
    combat(&mut root, &[first, second], None);
    let packets = root.observe(defending).stack;
    assert_eq!(packets.len(), 1);
    assert_eq!(
        packets[0].damage_event,
        Some(DamageTriggerView {
            dealer: Some(new_dealer),
            player: defending,
            amount: 3,
            combat: true
        })
    );
}

#[test]
fn cleanup_expires_the_grant_while_a_printed_attachment_trigger_keeps_both_damage_receipts() {
    let temporary = Card::from_name("Short Bow").unwrap();
    let printed = Card::from_name("Swiftfoot Boots").unwrap();
    let _fixture = fixture_rules::activate(&[(temporary, &GEAR), (printed, &PRINTED)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let bearer = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let granted = spawn(&mut game, player, temporary, Zone::Battlefield);
    let permanent = spawn(&mut game, player, printed, Zone::Battlefield);
    activate(&mut game, granted, 1, Some(bearer));
    activate(&mut game, permanent, 0, Some(bearer));
    activate(&mut game, granted, 0, None);
    assert_eq!(game.observe(player).temporary_abilities.len(), 1);
    let turn = game.state.turn;
    for _ in 0..100 {
        if game.state.turn > turn && game.state.active == player && game.state.step == Step::Main1 {
            break;
        }
        choose(&mut game, |a| {
            matches!(
                a,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    assert!(
        game.state.turn > turn && game.state.active == player && game.state.step == Step::Main1
    );
    assert!(game.observe(player).temporary_abilities.is_empty());
    combat(&mut game, &[bearer], None);
    let observation = game.observe(player.other());
    assert_eq!(observation.stack.len(), 1);
    let packet = &observation.stack[0];
    let dealer = game.object_ref(bearer);
    assert_eq!(packet.source().unwrap().object, game.object_ref(permanent));
    assert!(packet.attachment_trigger.is_none());
    assert_eq!(
        packet.damage_event,
        Some(DamageTriggerView {
            dealer: Some(dealer),
            player: player.other(),
            amount: 3,
            combat: true
        })
    );
    assert_eq!(
        packet.creature_combat_event.as_deref(),
        Some(&CreatureCombatEventView { dealer, amount: 3 })
    );
}

#[test]
fn independent_spell_grants_work_after_their_sources_leave_with_no_printed_damage_observer() {
    const EXTERNAL: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(
                TargetRule::OTHER_NONLAND_PERMANENT_YOU_CONTROL,
            )),
            &[Instruction::GrantTargetTriggerUntilEndOfTurn(0)],
        ),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::Granted(&ATTACHED),
            targets: TargetPlan::NONE,
            program: &[Instruction::LoseLife(
                PlayerSet::DamagedPlayer,
                AmountValue::Fixed(2),
            )],
        }],
        ..CardRules::EMPTY
    };
    const PLAIN: CardRules = CardRules {
        effect: Effect::Permanent,
        activated: &[EQUIP],
        ..CardRules::EMPTY
    };
    let gear = Card::from_name("Short Bow").unwrap();
    let first = Card::from_name("Opt").unwrap();
    let second = Card::Shock;
    let _fixture =
        fixture_rules::activate(&[(gear, &PLAIN), (first, &EXTERNAL), (second, &EXTERNAL)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let bearer = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let equipment = spawn(&mut game, player, gear, Zone::Battlefield);
    activate(&mut game, equipment, 0, Some(bearer));
    let spells = [first, second].map(|card| spawn(&mut game, player, card, Zone::Hand));
    for card in spells {
        cast(&mut game, card, Some(Target::Card(equipment)));
        settle(&mut game);
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }
    assert!(game.state.damage_sources.is_empty());
    combat(&mut game, &[bearer], None);
    let public = game.observe(player.other());
    assert_eq!(public.stack.len(), 2);
    for id in spells {
        assert!(public.stack.iter().any(|packet| {
            packet.source().unwrap().object == game.object_ref(equipment)
                && packet.attachment_trigger.as_ref().is_some_and(|grant| {
                    grant.grantor.card == id && grant.grantor != game.object_ref(id)
                })
                && packet.damage_event
                    == Some(DamageTriggerView {
                        dealer: Some(game.object_ref(bearer)),
                        player: player.other(),
                        amount: 2,
                        combat: true,
                    })
        }));
    }
    settle(&mut game);
    assert_eq!(
        game.observe(player.other()).players[player.other().index()].life,
        14
    );
}

#[test]
fn a_bearers_timed_trigger_does_not_turn_the_equipment_template_into_a_second_grant() {
    const BEARER: TriggeredAbility = TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Source,
            combat_only: true,
            opponent_only: true,
            one_or_more: false,
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::LoseLife(
            PlayerSet::DamagedPlayer,
            AmountValue::Fixed(1),
        )],
    };
    const TEMPORARY: CardRules = CardRules {
        triggers: &[BEARER],
        activated: &[
            ActivatedAbility {
                targets: EQUIP.targets,
                program: &[Instruction::GrantTargetTriggerUntilEndOfTurn(0)],
                ..GRANT
            },
            EQUIP,
        ],
        ..GEAR
    };
    const BOTH: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachmentTrigger(0)],
        }],
        ..TEMPORARY
    };
    const TWO_STATIC: CardRules = CardRules {
        static_groups: &[
            BOTH.static_groups[0],
            StaticAbilityGroup {
                line: 1,
                first_layer: AbilityLayer::Ability,
                fragments: &[StaticAbilityFragment::AttachmentConditionalTrigger {
                    ability: 0,
                    condition: StatValue::SourceUntapped,
                }],
            },
        ],
        ..TEMPORARY
    };
    let gear = Card::from_name("Short Bow").unwrap();
    for (rules, static_count) in [(&TEMPORARY, 0), (&BOTH, 1), (&TWO_STATIC, 2)] {
        let _fixture = fixture_rules::activate(&[(gear, rules)]);
        let player = Player::P1;
        let mut root = scenario(player);
        let bearer = put(&mut root, player, "Grizzly Bears", Zone::Battlefield);
        let equipment = spawn(&mut root, player, gear, Zone::Battlefield);
        activate(&mut root, equipment, 1, Some(bearer));
        for count in 0..=2 {
            let mut game = root.clone();
            for _ in 0..count {
                activate(&mut game, equipment, 0, Some(bearer));
            }
            combat(&mut game, &[bearer], None);
            let stack = game.observe(player).stack;
            assert_eq!(stack.len(), static_count + count);
            assert_eq!(
                stack
                    .iter()
                    .filter(|entry| entry.attachment_trigger.as_ref().unwrap().origin.is_some())
                    .count(),
                count
            );
            assert!(
                stack
                    .iter()
                    .all(|entry| entry.source().unwrap().object == game.object_ref(bearer))
            );
            settle(&mut game);
            assert_eq!(
                game.state.players[player.other().index()].life,
                18 - (static_count + count) as i128
            );
        }
    }
}
