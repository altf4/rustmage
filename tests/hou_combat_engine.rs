use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const ATTACKER: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesBlocked,
        targets: TargetPlan::NONE,
        program: &[Instruction::LoseLife(PlayerSet::EventPlayer, 3)],
    }],
    ..CardRules::EMPTY
};

const GRANT: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::AttachmentTrigger(0)],
}];

const EQUIPMENT: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::SelfBecomesBlocked),
        targets: TargetPlan::NONE,
        program: &[Instruction::LoseLife(PlayerSet::EventPlayer, 1)],
    }],
    static_groups: GRANT,
    extras: &CardExtras {
        equipment: Some(EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        }),
        static_ability_groups: GRANT,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn begin_combat(game: &mut Game) {
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    pass_pair(game);
}

fn block_twice(game: &mut Game, attacker: CardId, blockers: [CardId; 2]) {
    act(game, Action::FinishAttackers);
    pass_pair(game);
    for blocker in blockers {
        act(game, Action::Block { blocker, attacker });
    }
    act(game, Action::FinishBlockers);
}

#[test]
fn blocked_life_loss_keeps_the_planeswalkers_defender_in_an_opposing_copy() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &ATTACKER)]);
    let attacker_player = Player::P0;
    let defender_player = attacker_player.other();
    let mut game = scenario(attacker_player);
    let attacker = put(
        &mut game,
        attacker_player,
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let walker = put(
        &mut game,
        defender_player,
        "Chandra, Awakened Inferno",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 6);
    let blockers = ["Hill Giant", "Bear Cub"]
        .map(|name| put(&mut game, defender_player, name, Zone::Battlefield));

    begin_combat(&mut game);
    let defender = game.object_ref(walker);
    act(
        &mut game,
        Action::AttackPlaneswalker {
            card: attacker,
            defender,
        },
    );
    block_twice(&mut game, attacker, blockers);
    let [original] = game.state.stack.as_slice() else {
        panic!("two blockers cause one trigger");
    };
    let original = original.id;
    game.move_object(blockers[0], Zone::Exile);
    game.move_object(walker, Zone::Exile);

    game.state.players[defender_player.index()].mana = [0, 0, 0, 3, 0, 0];
    let copy = put(&mut game, defender_player, "Return the Favor", Zone::Hand);
    act(&mut game, Action::Pass);
    act(&mut game, Action::AnnounceCast { card: copy });
    act(&mut game, Action::ChooseMode { mode: 0 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Stack(original),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    pass_pair(&mut game);
    let copied = game.state.stack.last().unwrap();
    assert!(copied.is_copy);
    assert_eq!(copied.controller, defender_player);
    pass_pair(&mut game);
    assert_eq!(game.state.players[defender_player.index()].life, 17);
    settle(&mut game);
    assert_eq!(game.state.players[defender_player.index()].life, 14);
    assert_eq!(game.state.players[attacker_player.index()].life, 20);
    assert_eq!(game.state.step, Step::Blockers);
}

#[test]
fn two_equipped_instances_and_printed_afflict_each_trigger_once_on_the_bearer() {
    let dagger = Card::from_name("Spare Dagger").unwrap();
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &ATTACKER), (dagger, &EQUIPMENT)]);
    let player = Player::P1;
    let defender = player.other();
    let mut game = scenario(player);
    let attacker = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let equipment =
        [player, defender].map(|owner| spawn(&mut game, owner, dagger, Zone::Battlefield));
    for card in equipment {
        let source = game.object_ref(card);
        let target = game.object_ref(attacker);
        assert!(game.attach_equipment(source, target));
    }
    let blockers =
        ["Hill Giant", "Bear Cub"].map(|name| put(&mut game, defender, name, Zone::Battlefield));
    begin_combat(&mut game);
    act(&mut game, Action::Attack { card: attacker });
    block_twice(&mut game, attacker, blockers);
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    assert_eq!(game.state.stack.len(), 3);
    for packet in &game.state.stack {
        assert_eq!(packet.source.unwrap().id, attacker);
        assert_eq!(packet.controller, player);
    }
    // Once the ability is on the stack it does not depend on the attachment.
    game.move_object(equipment[0], Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.state.players[defender.index()].life, 15);
    assert_eq!(game.state.players[player.index()].life, 20);
}

const UNBLOCKED_SPELL: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksAndIsUnblocked,
        targets: TargetPlan::NONE,
        program: &[Instruction::CastFilteredHandFree(
            CastFilter::InstantSorcery,
        )],
    }],
    ..CardRules::EMPTY
};

const ATTACKING_TOKEN: Card = Card::from_catalogue_id(5329);
const CREATE_ATTACKER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokensAttacking {
            token: ATTACKING_TOKEN,
            amount: 1,
        }],
    }],
    ..CardRules::EMPTY
};
const UNBLOCKED_DRAW: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksAndIsUnblocked,
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn unblocked_attacker_offers_its_hand_sorcery_in_blockers_with_real_additional_costs() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &UNBLOCKED_SPELL)]);
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    let attacker = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let blocker = put(&mut game, other, "Hill Giant", Zone::Battlefield);
    let charm = put(&mut game, player, "Tormenting Voice", Zone::Hand);
    let discard = put(&mut game, player, "Forest", Zone::Hand);
    let creature = put(&mut game, player, "Bear Cub", Zone::Hand);
    let other_hand = put(&mut game, other, "Shock", Zone::Hand);
    begin_combat(&mut game);
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    assert!(game.state.stack.is_empty());
    pass_pair(&mut game);

    let mut blocked = game.clone();
    act(&mut blocked, Action::Block { blocker, attacker });
    act(&mut blocked, Action::FinishBlockers);
    blocked.move_object(blocker, Zone::Exile);
    assert!(blocked.state.stack.is_empty());

    act(&mut game, Action::FinishBlockers);
    assert_eq!(game.state.step, Step::Blockers);
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(game.state.players[other.index()].life, 20);
    pass_pair(&mut game);

    assert!(game.observe(other).resolution_free_casts.is_none());
    let free_cast = |object| Action::CastFreeDuringResolution {
        object,
        face: CastFace::Normal,
    };
    let own_creature = game.object_ref(creature);
    let opposing_spell = game.object_ref(other_hand);
    let sorcery = game.object_ref(charm);
    reject(&mut game, free_cast(own_creature));
    reject(&mut game, free_cast(opposing_spell));
    let mut declined = game.clone();
    act(&mut declined, Action::FinishResolutionCasts);
    reject(&mut declined, free_cast(sorcery));
    act(&mut game, free_cast(sorcery));
    let object = game.object_ref(discard);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay(&mut game);
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(&mut game, Action::FinishResolutionCasts);
    }
    let spell = game.state.stack.last().unwrap();
    assert_eq!(spell.source.unwrap().id, charm);
    assert_eq!(spell.cast.unwrap().payment, [0; 6]);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
    assert_eq!(game.state.players[other.index()].life, 20);
    assert_eq!(game.state.step, Step::Blockers);
}

#[test]
fn creature_that_entered_attacking_triggers_after_an_empty_block_declaration() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &CREATE_ATTACKER),
        (ATTACKING_TOKEN, &UNBLOCKED_DRAW),
    ]);
    let player = Player::P1;
    let mut game = scenario(player);
    let attacker = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    begin_combat(&mut game);
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    settle(&mut game);
    let token = game.controlled_token_ids(player).next().unwrap();
    assert!(game.state.attackers.iter().any(|row| row.card == token));
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
    pass_pair(&mut game);
    if game.state.pending == Pending::Blockers {
        act(&mut game, Action::FinishBlockers);
    }
    assert_eq!(game.state.step, Step::Blockers);
    let [trigger] = game.state.stack.as_slice() else {
        panic!("one unblocked trigger from a creature put onto the battlefield attacking");
    };
    assert_eq!(trigger.source.unwrap().id, token);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}

const EXERT_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureExertedByYou,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::DamagePlayers(PlayerSet::Opponent, 1),
            Instruction::GainLife(PlayerSet::Controller, 1),
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn paid_activated_exert_queues_an_event_even_when_the_same_untap_debt_overlaps() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &EXERT_OBSERVER)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let source = put(
        &mut game,
        player,
        "Basri, Tomorrow's Champion",
        Zone::Battlefield,
    );
    for times in 1..=2 {
        game.state.players[player.index()].mana[0] = 1;
        act(
            &mut game,
            Action::AnnounceActivate {
                card: source,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        assert!(game.state.stack.is_empty());
        pay(&mut game);
        assert_eq!(game.observe(player).exertions.unwrap().len(), 1);
        assert_eq!(game.state.stack.len(), 2);
        let trigger = game.state.stack.last().unwrap();
        assert_eq!(trigger.controller, player);
        assert_eq!(
            trigger.event_object.as_ref().unwrap().object,
            game.object_ref(source)
        );
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 20 + times);
        assert_eq!(game.state.players[opponent.index()].life, 20 - times);
        if times == 1 {
            let untap = put(&mut game, player, "Stony Strength", Zone::Hand);
            cast(&mut game, untap, Some(Target::Card(source)));
            settle(&mut game);
            assert!(!game.object_view(source).tapped);
        }
    }
}

const TWO_EXERT_CHOICES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::VIGILANCE,
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::AttackExert { trigger: Some(0) }],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::AttackExert { trigger: Some(1) }],
        },
    ],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::AttackExerted,
            targets: TargetPlan::NONE,
            program: &[Instruction::Grow {
                subject: Subject::Source,
                power: 2,
                toughness: 0,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::AttackExerted,
            targets: TargetPlan::NONE,
            program: &[Instruction::Grow {
                subject: Subject::Source,
                power: 0,
                toughness: 4,
            }],
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn each_paid_attack_exert_observes_its_exact_linked_slot_and_public_event() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &TWO_EXERT_CHOICES),
        (Card::HillGiant, &EXERT_OBSERVER),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    put(&mut game, player, "Hill Giant", Zone::Battlefield);
    put(&mut game, opponent, "Hill Giant", Zone::Battlefield);

    begin_combat(&mut game);
    act(&mut game, Action::Attack { card: source });
    reject(&mut game, Action::ChooseAttackExert { exert: true });
    act(&mut game, Action::FinishAttackers);
    assert_eq!(game.state.pending, Pending::AttackExert { player });
    assert!(game.state.stack.is_empty());
    assert!(game.observe(opponent).attack_exert_choice.is_none());
    let first = game.observe(player).attack_exert_choice.unwrap();
    assert_eq!(first.attacker, game.object_ref(source));
    assert_eq!(first.ability_line, 1);

    for (choices, expected_stats) in [
        ([false, false], (2, 3)),
        ([true, false], (4, 3)),
        ([false, true], (2, 7)),
        ([true, true], (4, 7)),
    ] {
        let mut branch = game.clone();
        act(&mut branch, Action::ChooseAttackExert { exert: choices[0] });
        assert_eq!(
            branch
                .observe(player)
                .attack_exert_choice
                .unwrap()
                .ability_line,
            2
        );
        assert!(branch.observe(player).exertions.is_none());
        act(&mut branch, Action::ChooseAttackExert { exert: choices[1] });
        while matches!(branch.state.pending, Pending::OrderTriggers { .. }) {
            choose(&mut branch, |action| {
                matches!(action, Action::PutTrigger { .. })
            });
        }
        let paid = choices.into_iter().filter(|&exert| exert).count();
        assert_eq!(branch.state.stack.len(), paid * 2);
        settle(&mut branch);
        assert_eq!(stats(&branch, source), expected_stats);
        assert!(!branch.object_view(source).tapped);
        assert_eq!(branch.state.players[player.index()].life, 20 + paid as i128);
        assert_eq!(
            branch.state.players[opponent.index()].life,
            20 - paid as i128
        );
        assert_eq!(
            branch
                .observe(player)
                .exertions
                .map_or(0, |rows| rows.len()),
            usize::from(paid > 0)
        );
    }
}

const COMBAT_SHIELD: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::PreventCombatDamageTo(Subject::Source)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn combat_shield_prevents_only_damage_received_by_the_exact_source_until_cleanup() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &COMBAT_SHIELD)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let blocker = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let shock = put(&mut game, opponent, "Shock", Zone::Hand);
    let land = put(&mut game, opponent, "Mountain", Zone::Battlefield);
    begin_combat(&mut game);
    act(&mut game, Action::Attack { card: source });
    act(&mut game, Action::FinishAttackers);
    settle(&mut game);

    let shield = game.observe(player).creature_damage_shields;
    assert_eq!(shield.len(), 1);
    act(&mut game, Action::Pass);
    act(&mut game, Action::TapMana { card: land });
    cast(&mut game, shock, Some(Target::Card(source)));
    settle(&mut game);
    assert_eq!(game.object_view(source).damage, 2);

    pass_pair(&mut game);
    act(
        &mut game,
        Action::Block {
            blocker,
            attacker: source,
        },
    );
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    assert!(game.on_battlefield(source));
    assert_eq!(game.object_view(source).damage, 2);
    assert_eq!(game.object_view(blocker).zone, Zone::Graveyard);

    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    assert!(game.observe(player).creature_damage_shields.is_empty());
}

#[test]
fn exerted_mana_source_in_spell_payment_queues_its_observer_at_priority() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &EXERT_OBSERVER)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let source = put(&mut game, player, "Oasis Ritualist", Zone::Battlefield);
    let spell = put(&mut game, player, "Bear Cub", Zone::Hand);
    for _ in 0..2 {
        put(&mut game, player, "Forest", Zone::Battlefield);
    }
    game.state.players[player.index()].mana = [0; 6];
    act(&mut game, Action::AnnounceCast { card: spell });
    let mana = Action::ActivateMana {
        card: source,
        ability: 1,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production: [0, 0, 0, 0, 2, 0],
    };

    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == mana)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, mana);
    assert_eq!(indexed.snapshot(), game.snapshot());
    assert_eq!(game.state.pending, Pending::PayCosts { player });
    assert!(game.state.stack.is_empty());
    assert_eq!(game.state.players[opponent.index()].life, 20);

    pay(&mut game);
    assert_eq!(game.state.stack.len(), 2);
    assert_eq!(game.state.stack[0].source.unwrap().id, spell);
    assert_eq!(
        game.observe(player).exertions.unwrap()[0].object,
        game.object_ref(source)
    );
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 21);
    assert_eq!(game.state.players[opponent.index()].life, 19);
    assert!(game.on_battlefield(spell));
}

#[test]
fn aborting_attack_tax_can_keep_or_undo_the_exerting_mana_receipt_and_observer() {
    const ATTACK_TAX: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::AttackControllerOrPlaneswalkerTax {
                amount: 1,
                condition: StatValue::Fixed(1),
            }],
        }],
        ..CardRules::EMPTY
    };
    let tax = Card::from_name("Arcane Signet").unwrap();
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &EXERT_OBSERVER), (tax, &ATTACK_TAX)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let attacker = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let ritualist = put(&mut game, player, "Oasis Ritualist", Zone::Battlefield);
    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    spawn(&mut game, opponent, tax, Zone::Battlefield);

    begin_combat(&mut game);
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    assert_eq!(game.state.pending, Pending::AttackPayment { player });
    act(
        &mut game,
        Action::ActivateMana {
            card: ritualist,
            ability: 1,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production: [0, 0, 0, 0, 2, 0],
        },
    );
    assert!(game.state.stack.is_empty());
    act(&mut game, Action::AbortAttackPayment);
    assert_eq!(game.state.pending, Pending::ManaRollback { player });

    for keep in [false, true] {
        let mut branch = game.clone();
        let action = Action::ChooseManaRollback { keep };
        let index = branch
            .legal_actions()
            .iter()
            .position(|a| *a == action)
            .unwrap();
        let mut indexed = branch.clone();
        indexed
            .apply_index(player, branch.revision(), index)
            .unwrap();
        act(&mut branch, action);
        assert_eq!(branch.snapshot(), indexed.snapshot());
        assert_eq!(branch.state.pending, Pending::Attackers);
        assert_eq!(branch.object_view(ritualist).tapped, keep);
        assert_eq!(branch.observe(player).exertions.is_some(), keep);
        assert_eq!(
            branch.state.players[player.index()].mana[4],
            if keep { 2 } else { 0 }
        );
        assert!(!branch.object_view(attacker).tapped);
        act(&mut branch, Action::FinishAttackers);
        if !keep {
            act(&mut branch, Action::TapMana { card: land });
        }
        choose(&mut branch, |action| {
            matches!(action, Action::PayAttackCost { .. })
        });
        assert_eq!(branch.state.stack.len(), usize::from(keep));
        settle(&mut branch);
        assert_eq!(
            branch.state.players[player.index()].life,
            20 + i128::from(keep)
        );
        assert_eq!(
            branch.state.players[opponent.index()].life,
            20 - i128::from(keep)
        );
    }
}

#[test]
fn attack_tax_cannot_sacrifice_the_exact_attacker_chosen_for_exert() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &TWO_EXERT_CHOICES)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let attacker = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let prospector = put(&mut game, player, "Skirk Prospector", Zone::Battlefield);
    let spare = put(&mut game, player, "Goblin Instigator", Zone::Battlefield);
    put(&mut game, player, "Maskwood Nexus", Zone::Battlefield);
    put(&mut game, player, "Mountain", Zone::Battlefield);
    put(
        &mut game,
        player.other(),
        "Baird, Steward of Argive",
        Zone::Battlefield,
    );
    begin_combat(&mut game);
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);

    let attacker = game.object_ref(attacker);
    let source = game.object_ref(prospector);
    let spare = game.object_ref(spare);
    let use_for_mana = |sacrifice| Action::AnnounceManaWithSacrifice {
        source,
        ability: 0,
        sacrifice,
    };
    let choose_exertion = |game: &mut Game, exert| {
        act(game, Action::ChooseAttackExert { exert });
        act(game, Action::ChooseAttackExert { exert: false });
        assert_eq!(game.state.pending, Pending::AttackPayment { player });
        assert_eq!(game.observe(player).attack_payment.unwrap().generic, 1);
    };
    let finish_tax = |game: &mut Game| {
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(game);
        }
        choose(game, |action| {
            matches!(action, Action::PayAttackCost { .. })
        });
    };

    let mut declined = game.clone();
    choose_exertion(&mut declined, false);
    act(&mut declined, use_for_mana(attacker));
    finish_tax(&mut declined);
    assert_eq!(declined.object_view(attacker.card).zone, Zone::Graveyard);
    assert!(declined.observe(player).exertions.is_none());

    choose_exertion(&mut game, true);
    reject(&mut game, use_for_mana(attacker));

    let announcement = Action::AnnounceMana {
        card: prospector,
        ability: 0,
        counter_payment: Counters::default(),
        production: [0, 0, 0, 1, 0, 0],
    };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == announcement)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    let pay_attacker = Action::ChooseAdditionalCost { object: attacker };
    let pay_spare = Action::ChooseAdditionalCost { object: spare };
    assert!(!indexed.legal_actions().contains(&pay_attacker));
    reject(&mut indexed, pay_attacker);
    let pending = indexed.snapshot();
    assert_eq!(
        indexed.apply_index(player, indexed.revision(), indexed.legal_actions().len()),
        Err(Error::IllegalAction),
    );
    assert_eq!(indexed.snapshot(), pending);
    let index = indexed
        .legal_actions()
        .iter()
        .position(|a| *a == pay_spare)
        .unwrap();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    finish_tax(&mut indexed);

    act(&mut game, use_for_mana(spare));
    finish_tax(&mut game);
    for branch in [&game, &indexed] {
        assert_eq!(branch.object_view(spare.card).zone, Zone::Graveyard);
        assert_eq!(branch.object_view(attacker.card).zone, Zone::Battlefield);
        assert_eq!(branch.object_ref(attacker.card), attacker);
        assert_eq!(
            branch.observe(player).exertions.unwrap()[0].object,
            attacker
        );
        assert!(
            branch
                .state
                .attackers
                .iter()
                .any(|row| row.card == attacker.card)
        );
    }
}

#[test]
fn attack_exert_cost_follows_the_exact_permanent_even_if_it_no_longer_attacks() {
    const ANIMATED_EXERTION: CardRules = CardRules {
        effect: Effect::Permanent,
        ..TWO_EXERT_CHOICES
    };
    let prism = Card::from_name("Prophetic Prism").unwrap();
    let _rules = fixture_rules::activate(&[(prism, &ANIMATED_EXERTION)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let attacker = spawn(&mut game, player, prism, Zone::Battlefield);
    let glyph = put(&mut game, player, "Zoetic Glyph", Zone::Hand);
    let mountain = put(&mut game, player, "Mountain", Zone::Battlefield);
    put(
        &mut game,
        opponent,
        "Baird, Steward of Argive",
        Zone::Battlefield,
    );
    cast(&mut game, glyph, Some(Target::Card(attacker)));
    settle(&mut game);
    assert!(game.is_creature(attacker));

    begin_combat(&mut game);
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    act(&mut game, Action::ChooseAttackExert { exert: true });
    act(&mut game, Action::ChooseAttackExert { exert: false });
    act(&mut game, Action::TapMana { card: mountain });
    let exact = game.object_ref(attacker);
    let payment = Action::PayAttackCost {
        payment: [0, 0, 0, 1, 0, 0],
    };

    for changed_controller in [false, true] {
        let mut branch = game.clone();
        // Attack-score exclusions do not erase the exact cost. Exercise these
        // projected outcomes without opening a priority window during payment.
        if changed_controller {
            branch.change_controller(exact, opponent);
        } else {
            branch.move_object(glyph, Zone::Hand);
            assert!(!branch.is_creature(attacker));
        }
        assert_eq!(branch.object_ref(attacker), exact);
        assert_eq!(branch.object_view(attacker).zone, Zone::Battlefield);
        act(&mut branch, payment.clone());
        assert!(branch.state.attackers.is_empty());
        let rows = branch.observe(player).exertions.unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].object, exact);
        assert_eq!(rows[0].player, player);
        let trigger = branch.state.stack.last().unwrap();
        assert_eq!(trigger.source.unwrap().object, exact);
        assert_eq!(
            trigger.controller,
            if changed_controller { opponent } else { player }
        );
    }

    game.move_object(attacker, Zone::Exile);
    game.move_object(attacker, Zone::Battlefield);
    assert_ne!(game.object_ref(attacker), exact);
    assert!(!game.legal_actions().contains(&payment));
    reject(&mut game, payment);
    assert!(game.observe(player).exertions.is_none());
}

#[test]
fn sacrificing_a_copy_provider_preserves_the_locked_exert_but_loses_its_linked_trigger() {
    const EQUIPMENT_MANA: CardRules = CardRules {
        effect: Effect::Creature(1, 1),
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::Sacrifice,
                    filter: SacrificeFilter {
                        kinds: 16,
                        subtype: Some("Equipment"),
                        other: false,
                        source_only: false,
                        nonland: false,
                        tokens: None,
                        keywords: Keywords::NONE,
                        artifact_enchantment_or_token: false,
                    },
                }),
                ..ActivationCost::ZERO
            },
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cycling: false,
            exhaust: false,
            sorcery: false,
            targets: TargetPlan::NONE,
            once_per_turn: false,
            program: &[Instruction::AddMana(ManaProduction::Fixed([
                0, 0, 0, 1, 0, 0,
            ]))],
        }],
        ..CardRules::EMPTY
    };
    let elf = Card::LlanowarElves;
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &TWO_EXERT_CHOICES),
        (Card::HillGiant, &EXERT_OBSERVER),
        (elf, &EQUIPMENT_MANA),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let donor = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let observer = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let elf = spawn(&mut game, player, elf, Zone::Battlefield);
    let motivator = put(&mut game, player, "Goblin Motivator", Zone::Battlefield);
    let mountain = put(&mut game, player, "Mountain", Zone::Battlefield);
    let blade = put(&mut game, player, "Blade of Shared Souls", Zone::Hand);
    put(
        &mut game,
        opponent,
        "Baird, Steward of Argive",
        Zone::Battlefield,
    );

    cast(&mut game, blade, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    let attacker = game.object_view(blade).attached_to.unwrap();
    let original = game.object_view(attacker.card).card;
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(donor),
        },
    );
    pass_pair(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.object_view(attacker.card).card, Card::GrizzlyBears);
    let origin = game
        .object_view(attacker.card)
        .temporary_copy
        .unwrap()
        .active_origin;
    act(
        &mut game,
        Action::AnnounceActivate {
            card: motivator,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(attacker.card),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);

    begin_combat(&mut game);
    act(
        &mut game,
        Action::Attack {
            card: attacker.card,
        },
    );
    act(&mut game, Action::FinishAttackers);
    act(&mut game, Action::ChooseAttackExert { exert: true });
    act(&mut game, Action::ChooseAttackExert { exert: false });
    assert_eq!(game.state.pending, Pending::AttackPayment { player });

    let payment = Action::PayAttackCost {
        payment: [0, 0, 0, 1, 0, 0],
    };
    let finish = |game: &mut Game, linked| {
        act(game, payment.clone());
        let exertions = game.observe(player).exertions.unwrap();
        assert_eq!(exertions.len(), 1);
        assert_eq!(exertions[0].object, attacker);
        assert_eq!(exertions[0].player, player);
        assert!(
            game.state
                .attackers
                .iter()
                .any(|row| row.card == attacker.card)
        );
        while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            choose(game, |action| matches!(action, Action::PutTrigger { .. }));
        }
        assert_eq!(game.state.stack.len(), if linked { 2 } else { 1 });
        assert!(
            game.state
                .stack
                .iter()
                .any(|item| item.source.unwrap().id == observer)
        );
        settle(game);
        assert_eq!(game.state.players[player.index()].life, 21);
        assert_eq!(game.state.players[opponent.index()].life, 19);
    };

    let mut intact = game.clone();
    act(&mut intact, Action::TapMana { card: mountain });
    finish(&mut intact, true);
    assert_eq!(stats(&intact, attacker.card), (4, 3));

    let mut reacquired = game.clone();
    act(&mut reacquired, Action::TapMana { card: mountain });
    // Exercise two acquisitions of the identical name and definition without
    // allowing priority between locked costs during the declaration.
    reacquired.apply_temporary_copy(
        attacker,
        CopyRecipe::new(Card::GrizzlyBears),
        CopyDeadline::EndOfTurn,
    );
    assert_eq!(
        reacquired.object_view(attacker.card).card,
        Card::GrizzlyBears
    );
    assert_ne!(
        reacquired
            .object_view(attacker.card)
            .temporary_copy
            .unwrap()
            .active_origin,
        origin,
    );

    let source = game.object_ref(elf);
    let sacrifice = game.object_ref(blade);
    act(
        &mut game,
        Action::AnnounceManaWithSacrifice {
            source,
            ability: 0,
            sacrifice,
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert_eq!(game.object_view(blade).zone, Zone::Graveyard);
    assert_eq!(game.object_ref(attacker.card), attacker);
    assert_eq!(game.object_view(attacker.card).card, original);
    assert!(game.object_view(attacker.card).temporary_copy.is_none());
    finish(&mut game, false);
    finish(&mut reacquired, false);
}
