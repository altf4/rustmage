//! Graveyard attack observers, intervening threshold and exact paid return.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const PAYMENT: Mana = [0, 0, 1, 0, 2, 0];

const GRAVEYARD_ATTACKER: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::InterveningIf {
                guard: StepGuard::Expression {
                    value: StatValue::GraveyardCards,
                    minimum: Some(7),
                    maximum: None,
                },
                event: &TriggerCondition::ControlledSubtypeAttackDeclaration("Rat"),
            },
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayCosts {
                costs: &[ResolutionCost {
                    mana: ManaCost {
                        colored: [0, 0, 1, 0, 0, 0],
                        generic: 2,
                    },
                    ..ResolutionCost::FREE
                }],
                skip: 1,
            },
            Instruction::ReturnSourceTappedAttacking,
        ],
    }],
    ..CardRules::EMPTY
};

fn graveyard(game: &mut Game, player: Player, filler_count: usize) -> (CardId, Vec<CardId>) {
    let source = put(game, player, "Hill Giant", Zone::Hand);
    game.move_object(source, Zone::Graveyard);
    let fillers = (0..filler_count)
        .map(|_| put(game, player, "Forest", Zone::Graveyard))
        .collect();
    (source, fillers)
}

fn attack(game: &mut Game, attackers: &[CardId]) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    game.state.priority = game.state.active;
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

fn resolve_top(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn a_threshold_group_checks_the_graveyard_before_queueing_and_again_before_payment() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &GRAVEYARD_ATTACKER)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let (source, fillers) = graveyard(&mut game, player, 5);
        graveyard(&mut game, player.other(), 6);
        let first = put(&mut game, player, "Burglar Rat", Zone::Battlefield);
        let second = put(&mut game, player, "Burglar Rat", Zone::Battlefield);
        let non_rat = put(&mut game, player, "Bear Cub", Zone::Battlefield);

        let mut six_cards = game.clone();
        attack(&mut six_cards, &[first, second]);
        assert!(six_cards.state.stack.is_empty());

        put(&mut game, player, "Forest", Zone::Graveyard);
        let mut no_rat = game.clone();
        attack(&mut no_rat, &[non_rat]);
        assert!(no_rat.state.stack.is_empty());

        let mut not_in_graveyard = game.clone();
        not_in_graveyard.move_object(source, Zone::Battlefield);
        put(&mut not_in_graveyard, player, "Forest", Zone::Graveyard);
        attack(&mut not_in_graveyard, &[first, second]);
        assert!(not_in_graveyard.state.stack.is_empty());

        let watched = game.object_ref(source);
        attack(&mut game, &[first, second]);
        assert_eq!(game.state.stack.len(), 1);
        let packet = game.state.stack.last().unwrap();
        assert_eq!(packet.source().unwrap().object, watched);
        assert!(packet.targets.is_empty());
        assert_eq!(packet.controller, player);
        game.state.players[player.index()].mana = PAYMENT;

        let mut falls_below = game.clone();
        falls_below.move_object(fillers[0], Zone::Exile);
        resolve_top(&mut falls_below);
        assert_eq!(falls_below.state.pending, Pending::Priority);
        assert_eq!(falls_below.object_view(source).zone, Zone::Graveyard);
        assert_eq!(falls_below.state.players[player.index()].mana, PAYMENT);

        let mut decline = game.clone();
        resolve_top(&mut decline);
        act(&mut decline, Action::DeclineResolutionMana);
        assert_eq!(decline.object_view(source).zone, Zone::Graveyard);
        assert_eq!(decline.state.players[player.index()].mana, PAYMENT);

        let mut stale = game.clone();
        stale.move_object(source, Zone::Exile);
        stale.move_object(source, Zone::Graveyard);
        let replacement = stale.object_ref(source);
        resolve_top(&mut stale);
        act(&mut stale, Action::PayResolutionMana { payment: PAYMENT });
        assert_eq!(stale.object_ref(source), replacement);
        assert_eq!(stale.object_view(source).zone, Zone::Graveyard);
    }
}

#[test]
fn paid_return_chooses_the_defender_without_declaring_another_attacker() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &GRAVEYARD_ATTACKER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let (source, _) = graveyard(&mut game, player, 6);
    let rat = put(&mut game, player, "Burglar Rat", Zone::Battlefield);
    let opponent = player.other();
    let walker = put(
        &mut game,
        opponent,
        "Kaito, Cunning Infiltrator",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 3);
    let origin = game.object_ref(source);
    attack(&mut game, &[rat]);
    game.state.players[player.index()].mana = PAYMENT;
    resolve_top(&mut game);
    act(&mut game, Action::PayResolutionMana { payment: PAYMENT });
    assert_eq!(
        game.state.pending,
        Pending::EntryAttackingDefender { player }
    );

    let choose = Action::ChooseEntryAttackingDefender {
        defender: CombatDefender::Planeswalker(game.object_ref(walker)),
    };
    let saved = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == choose)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, choose);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_ne!(game.object_ref(source), origin);
    assert_eq!(game.object_view(source).zone, Zone::Battlefield);
    assert!(game.object_view(source).tapped);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    assert_eq!(game.declared_attackers_this_turn(player), 1);
    assert!(
        game.state
            .attackers
            .iter()
            .any(|attack| attack.card == source
                && attack.defender == Some(CombatDefender::Planeswalker(game.object_ref(walker))))
    );
    assert!(game.state.stack.is_empty());
    assert!(game.state.pending_triggers.is_empty());

    indexed.restore(&saved).unwrap();
    act(
        &mut indexed,
        Action::ChooseEntryAttackingDefender {
            defender: CombatDefender::Player(opponent),
        },
    );
    assert!(
        indexed
            .state
            .attackers
            .iter()
            .any(|attack| attack.card == source
                && attack.defender == Some(CombatDefender::Player(opponent)))
    );
    assert_eq!(indexed.declared_attackers_this_turn(player), 1);
}

#[test]
fn reanimation_attack_uses_signed_live_and_departed_toughness_and_sacrifices_exact_entrant() {
    const GRAVEYARD_CREATURE: TargetRule = TargetRule::Object {
        zone: TargetZone::Graveyard,
        kinds: 1,
        relation: 0,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    };
    const GRAVEYARD_ELEMENTAL: TargetRule = TargetRule::Filtered {
        base: &GRAVEYARD_CREATURE,
        predicate: &TargetPredicate::Subtype("Elemental"),
    };
    const ATTACKER: CardRules = CardRules {
        effect: Effect::Creature(1, 2),
        keywords: Keywords::HASTE,
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
                base: &GRAVEYARD_ELEMENTAL,
                predicate: &TargetPredicate::ToughnessLessThanSourceToughness,
            })),
            program: &[Instruction::ReturnTargetTappedAttackingWithDelayedSacrifice],
        }],
        ..CardRules::EMPTY
    };
    const RETURNED: CardRules = CardRules {
        effect: Effect::Creature(1, 1),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 3)],
        }],
        ..CardRules::EMPTY
    };
    const NEGATIVE: CardRules = CardRules {
        effect: Effect::Creature(1, -1),
        ..CardRules::EMPTY
    };

    let small = Card::from_name("Brushfire Elemental").unwrap();
    let negative = Card::from_name("Flamekin Gildweaver").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &ATTACKER),
        (small, &RETURNED),
        (negative, &NEGATIVE),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut root = scenario(player);
    let source = put(&mut root, player, "Hill Giant", Zone::Battlefield);
    let small = spawn(&mut root, player, small, Zone::Graveyard);
    let equal = put(&mut root, player, "Flamebraider", Zone::Graveyard);
    let signed = spawn(&mut root, player, negative, Zone::Graveyard);
    let wrong_type = put(&mut root, player, "Burglar Rat", Zone::Graveyard);
    let opposing = put(&mut root, opponent, "Brushfire Elemental", Zone::Graveyard);
    let walker = put(
        &mut root,
        opponent,
        "Kaito, Cunning Infiltrator",
        Zone::Battlefield,
    );
    root.add_counter(walker, CounterKind::Loyalty, 3);
    let cut = |card| Action::ChooseTarget {
        target: Target::Card(card),
    };

    let mut boosted = root.clone();
    boosted.state.objects[source as usize].growth.toughness = 1;
    attack(&mut boosted, &[source]);
    act(&mut boosted, cut(equal));

    let mut equal_again = boosted.clone();
    equal_again.state.objects[source as usize].growth.toughness = 0;
    resolve_top(&mut equal_again);
    assert_eq!(equal_again.object_view(equal).zone, Zone::Graveyard);
    assert!(equal_again.observe(player).delayed_sacrifices.is_empty());

    let attacker = boosted.object_ref(source);
    boosted.move_object(source, Zone::Exile);
    boosted.move_object(source, Zone::Battlefield);
    assert_ne!(boosted.object_ref(source), attacker);
    resolve_top(&mut boosted);
    assert_eq!(
        boosted.state.pending,
        Pending::EntryAttackingDefender { player }
    );
    act(
        &mut boosted,
        Action::ChooseEntryAttackingDefender {
            defender: CombatDefender::Player(opponent),
        },
    );
    assert_eq!(boosted.object_view(equal).zone, Zone::Battlefield);

    attack(&mut root, &[source]);
    for forbidden in [equal, wrong_type, opposing] {
        assert!(!root.legal_actions().contains(&cut(forbidden)));
        reject(&mut root, cut(forbidden));
    }
    let mut negative_lki = root.clone();
    act(&mut negative_lki, cut(signed));
    let signed_ref = negative_lki.object_ref(signed);
    negative_lki.state.objects[source as usize].growth.toughness = -4;
    negative_lki.move_object(source, Zone::Exile);
    resolve_top(&mut negative_lki);
    assert_eq!(negative_lki.object_ref(signed), signed_ref);
    assert_eq!(negative_lki.object_view(signed).zone, Zone::Graveyard);
    assert!(negative_lki.observe(player).delayed_sacrifices.is_empty());

    act(&mut root, cut(small));
    let graveyard = root.object_ref(small);
    resolve_top(&mut root);
    assert_eq!(
        root.state.pending,
        Pending::EntryAttackingDefender { player }
    );
    let defender = CombatDefender::Planeswalker(root.object_ref(walker));
    let choice = Action::ChooseEntryAttackingDefender { defender };
    let saved = root.snapshot();
    let index = root
        .legal_actions()
        .iter()
        .position(|a| *a == choice)
        .unwrap();
    let mut indexed = root.clone();
    indexed.apply_index(player, root.revision(), index).unwrap();
    act(&mut root, choice);
    assert_eq!(root.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    assert_eq!(indexed.object_ref(small), graveyard);

    let returned = root.object_ref(small);
    assert_ne!(returned, graveyard);
    assert!(root.object_view(small).tapped);
    assert!(
        root.state
            .attackers
            .iter()
            .any(|attack| attack.card == small && attack.defender == Some(defender))
    );
    assert_eq!(root.declared_attackers_this_turn(player), 1);
    assert!(root.state.stack.is_empty());
    assert_eq!(root.state.players[player.index()].life, 20);
    let delayed = root.observe(player).delayed_sacrifices;
    assert_eq!(delayed.len(), 1);
    assert!(!delayed[0].own_end_step);
    assert_eq!(delayed[0].tokens, [returned]);

    let mut stolen = root.clone();
    stolen.change_controller(returned, opponent);
    let mut blinked = root.clone();
    blinked.move_object(small, Zone::Exile);
    blinked.move_object(small, Zone::Battlefield);
    assert_ne!(blinked.object_ref(small), returned);
    for (mut branch, expected) in [
        (root, Zone::Graveyard),
        (stolen, Zone::Battlefield),
        (blinked, Zone::Battlefield),
    ] {
        branch.begin_step(Step::End);
        branch.prepare_triggers();
        settle(&mut branch);
        assert_eq!(branch.object_view(small).zone, expected);
        assert!(branch.observe(player).delayed_sacrifices.is_empty());
    }
}
