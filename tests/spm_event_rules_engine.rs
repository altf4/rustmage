//! Frozen play origins and actual combat events.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const ORIGINS: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::PlayFromOutsideOwnHand(
                &TriggerCondition::SpellCastOrLandPlayed,
            ),
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::CastFromExile(&TriggerCondition::SpellCastOrLandPlayed),
            targets: TargetPlan::NONE,
            program: &[Instruction::Draw(PlayerSet::Controller, 1)],
        },
    ],
    ..CardRules::EMPTY
};

const LAND_RETURN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 2,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        &[Instruction::ReturnToBattlefield],
    ),
    ..CardRules::EMPTY
};

fn order_triggers(game: &mut Game) {
    for _ in 0..4 {
        if !matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            return;
        }
        choose(game, |action| matches!(action, Action::PutTrigger { .. }));
    }
    panic!("expected at most four simultaneous triggers");
}

fn declare(game: &mut Game, attackers: &[CardId]) {
    game.begin_step(Step::BeginCombat);
    act(game, Action::Pass);
    act(game, Action::Pass);
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

const COMBAT_COPY: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::HASTE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::FilteredEntersYou(EntryPredicate::SourceOr(
                &EntryPredicate::Kinds(32),
            )),
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::PlayerDamaged {
                subject: DamageSubject::SourceOrControlledEnchantedCreature,
                combat_only: true,
                opponent_only: false,
                one_or_more: false,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::MayCopyNonlegendaryPermanentOncePerTurn { kinds: 32 }],
        },
    ],
    ..CardRules::EMPTY
};

fn reach_copy_choice(game: &mut Game) {
    for _ in 0..24 {
        if matches!(game.state.pending, Pending::EffectChoice { .. }) {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass | Action::FinishBlockers | Action::PutTrigger { .. }
            )
        });
    }
    panic!("combat copy choice exceeded action budget");
}

#[test]
fn enchanted_creature_combat_allows_one_untargeted_aura_copy_per_turn() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &COMBAT_COPY)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Hill Giant", Zone::Hand);
    cast(&mut game, source, None);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 21);
    let enchanted = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let unenchanted = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let defender = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let foreign = put(
        &mut game,
        p.other(),
        "Witness Protection",
        Zone::Battlefield,
    );
    game.state.objects[foreign as usize].attached_to = Some(game.object_ref(enchanted));
    let aura = put(&mut game, p, "Witness Protection", Zone::Battlefield);
    game.state.objects[aura as usize].attached_to = Some(game.object_ref(defender));
    game.state.objects[aura as usize].tapped = true;
    game.add_counter(aura, CounterKind::PlusOne, 1);
    let legendary = put(&mut game, p, "Growing Rites of Itlimoc", Zone::Battlefield);
    assert!(game.object_view(legendary).card.is_legendary());
    declare(&mut game, &[source, enchanted, unenchanted]);
    reach_copy_choice(&mut game);
    let current = &game.state.resolving.as_ref().unwrap().item;
    assert!(current.targets.is_empty());
    assert_eq!(game.state.stack.len(), 1);
    let mut dealers = [
        current.damage_event.unwrap().dealer.unwrap(),
        game.state.stack[0].damage_event.unwrap().dealer.unwrap(),
    ];
    dealers.sort_unstable();
    let mut expected = [game.object_ref(source), game.object_ref(enchanted)];
    expected.sort_unstable();
    assert_eq!(dealers, expected);
    for id in [unenchanted, foreign, legendary] {
        let ineligible = Action::ChooseEffectObject {
            object: game.object_ref(id),
        };
        reject(&mut game, ineligible);
    }
    let root = game.snapshot();
    for decline_first in [false, true] {
        game.restore(&root).unwrap();
        if decline_first {
            act(&mut game, Action::ChooseOptional { accept: false });
            reach_copy_choice(&mut game);
        }
        let action = Action::ChooseEffectObject {
            object: game.object_ref(aura),
        };
        let index = game
            .legal_actions()
            .iter()
            .position(|a| a == &action)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(p, indexed.revision(), index).unwrap();
        act(&mut game, action);
        assert_eq!(indexed.snapshot(), game.snapshot());
        let attach_to = game.object_ref(unenchanted);
        act(
            &mut game,
            Action::ChooseAuraAttachment { object: attach_to },
        );
        settle(&mut game);
        let copies = game
            .observe(p)
            .objects
            .into_iter()
            .filter(|o| o.zone == Zone::Battlefield && o.copy_recipe.is_some())
            .collect::<Vec<_>>();
        assert_eq!(copies.len(), 1);
        assert_eq!(copies[0].card, game.object_view(aura).card);
        assert_eq!(copies[0].attached_to, Some(attach_to));
        assert!(!copies[0].tapped);
        assert_eq!(copies[0].counters.get(CounterKind::PlusOne), 0);
        assert_eq!(game.state.players[p.index()].life, 22);
    }
}

#[test]
fn copy_choice_limit_tracks_each_controller_of_the_same_permanent() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &COMBAT_COPY)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let source_ref = game.object_ref(source);
    let own_enchantment = put(&mut game, player, "Omniscience", Zone::Battlefield);
    let other_enchantment = put(&mut game, opponent, "Omniscience", Zone::Battlefield);
    let combat_hit = |game: &mut Game, recipient| {
        let event = DamageEvent {
            source: game.damage_source(source),
            target: Target::Player(recipient),
            amount: 1,
            combat: true,
            preventable: true,
        };
        game.apply_damage_batch(&[event]);
        game.prepare_triggers();
    };

    combat_hit(&mut game, opponent);
    reach_copy_choice(&mut game);
    assert_eq!(game.actor(), Some(player));
    let first_copy = Action::ChooseEffectObject {
        object: game.object_ref(own_enchantment),
    };
    act(&mut game, first_copy);
    settle(&mut game);
    combat_hit(&mut game, opponent);
    assert!(game.state.stack.is_empty());

    game.change_controller(source_ref, opponent);
    combat_hit(&mut game, player);
    assert_eq!(game.state.stack.len(), 1);
    game.change_controller(source_ref, player);
    reach_copy_choice(&mut game);
    assert_eq!(game.actor(), Some(opponent));
    let wrong = Action::ChooseEffectObject {
        object: game.object_ref(own_enchantment),
    };
    reject(&mut game, wrong);
    let copy = Action::ChooseEffectObject {
        object: game.object_ref(other_enchantment),
    };
    act(&mut game, copy);
    settle(&mut game);
    assert_eq!(
        game.observe(player)
            .objects
            .iter()
            .filter(|object| object.zone == Zone::Battlefield && object.copy_recipe.is_some())
            .map(|object| object.controller)
            .collect::<Vec<_>>(),
        [player, opponent]
    );

    combat_hit(&mut game, opponent);
    assert!(game.state.stack.is_empty());
    game.change_controller(source_ref, opponent);
    combat_hit(&mut game, player);
    assert!(game.state.stack.is_empty());

    game.change_controller(source_ref, player);
    game.move_object(source, Zone::Exile);
    game.move_object(source, Zone::Battlefield);
    game.prepare_triggers();
    settle(&mut game);
    assert_ne!(game.object_ref(source), source_ref);
    combat_hit(&mut game, opponent);
    reach_copy_choice(&mut game);
    assert_eq!(game.actor(), Some(player));
}

#[test]
fn exile_and_offhand_observers_distinguish_land_plays_casts_and_direct_entries() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &ORIGINS),
        (Card::Divination, &LAND_RETURN),
    ]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let hand = put(&mut game, player, "Forest", Zone::Hand);
        let exile = put(&mut game, player, "Mountain", Zone::Exile);
        let grave = put(&mut game, player, "Island", Zone::Graveyard);
        let shock = put(&mut game, player, "Shock", Zone::Exile);
        game.grant_exile_play_permission(player, game.object_ref(exile), false);
        game.grant_exile_play_permission(player, game.object_ref(shock), false);

        let spell = put(&mut game, player, "Divination", Zone::Hand);
        cast(&mut game, spell, Some(Target::Card(grave)));
        settle(&mut game);
        assert_eq!(game.object_view(grave).zone, Zone::Battlefield);
        assert!(
            !game.state.players[player.index()]
                .turn_facts
                .played_from_outside_own_hand
        );
        assert_eq!(game.state.players[player.index()].life, 20);

        let before = game.snapshot();
        let mut indexed = game.clone();
        let play = Action::PlayLand { card: exile };
        let revision = game.revision();
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == play)
            .unwrap();
        indexed.apply_index(player, revision, index).unwrap();
        act(&mut game, play);
        assert_eq!(game.snapshot(), indexed.snapshot());

        indexed.restore(&before).unwrap();
        assert_eq!(
            indexed.apply_index(player, revision, index),
            Err(Error::StaleRevision)
        );
        act(&mut indexed, Action::PlayLand { card: hand });
        settle(&mut indexed);
        assert_eq!(indexed.state.players[player.index()].life, 20);
        assert!(
            !indexed.state.players[player.index()]
                .turn_facts
                .played_from_outside_own_hand
        );

        order_triggers(&mut game);
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 21);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
        assert!(
            game.state.players[player.index()]
                .turn_facts
                .played_from_outside_own_hand
        );

        act(&mut game, Action::AnnounceExile { card: shock });
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(player.other()),
            },
        );
        pay(&mut game);
        order_triggers(&mut game);
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 22);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
        assert_eq!(game.state.players[player.other().index()].life, 18);
    }
}

const COMBAT_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::ControlledSubtypeAttackAtLeast {
                subtype: "Bird",
                minimum: 2,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 3)],
        },
        TriggeredAbility {
            condition: TriggerCondition::ControlledCreatureAttacksWithKeyword(Keywords::FLYING),
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn declaration_counts_qualified_subtypes_once_and_live_keywords_per_attacker() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &COMBAT_OBSERVER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let first = put(&mut game, player, "Healer's Hawk", Zone::Battlefield);
    let second = put(&mut game, player, "Healer's Hawk", Zone::Battlefield);
    let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);

    let mut one = game.clone();
    declare(&mut one, &[first, bear]);
    settle(&mut one);
    assert_eq!(one.state.players[player.index()].life, 21);

    declare(&mut game, &[first, second, bear]);
    order_triggers(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 25);
}

const CAST_VALUE_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            guard: StepGuard::CastManaValueAtLeastFourThisTurn,
            event: &TriggerCondition::SelfAttacks,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 3)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn a_real_x_cast_sets_the_threshold_before_an_observer_enters() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &CAST_VALUE_OBSERVER)]);
    let player = Player::P0;
    for x in [1, 2] {
        let mut game = scenario(player);
        let finale = put(&mut game, player, "Finale of Revelation", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: finale });
        act(&mut game, Action::ChooseX { value: x });
        pay(&mut game);
        assert_eq!(
            game.state.players[player.index()]
                .turn_facts
                .cast_mana_value_at_least_four,
            x == 2
        );
        assert!(
            !game.state.players[player.other().index()]
                .turn_facts
                .cast_mana_value_at_least_four
        );
        settle(&mut game);
        let attacker = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        declare(&mut game, &[attacker]);
        settle(&mut game);
        assert_eq!(
            game.state.players[player.index()].life,
            if x == 2 { 23 } else { 20 }
        );
    }
}

const DAMAGE_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        cycling: false,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost::ZERO,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        program: &[Instruction::DamageWithController {
            damage: 2,
            controller_damage: 2,
        }],
        sorcery: false,
        once_per_turn: false,
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceDealtDamageAtLeast(4),
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn source_threshold_counts_actual_simultaneous_damage_after_prevention() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &DAMAGE_OBSERVER)]);
    let player = Player::P0;
    for shield in [false, true] {
        let mut game = scenario(player);
        let dealer = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let recipient = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        if shield {
            game.add_counter(recipient, CounterKind::Shield, 1);
        }
        act(
            &mut game,
            Action::AnnounceActivate {
                card: dealer,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(recipient),
            },
        );
        if game
            .legal_actions()
            .iter()
            .any(|action| matches!(action, Action::PayCosts { .. }))
        {
            pay(&mut game);
        }
        settle(&mut game);
        assert_eq!(game.state.players[player.other().index()].life, 18);
        assert_eq!(
            game.state.players[player.index()].cards_drawn_this_turn,
            u64::from(!shield)
        );
        assert_eq!(
            game.object_view(recipient).zone,
            if shield {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
    }
}

const OPPONENT_LOSS_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LifeLostExactly {
            relation: CastRelation::Opponent,
            amount: 1,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

fn finish_combat(game: &mut Game) {
    for _ in 0..24 {
        if game.state.step == Step::EndCombat {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass | Action::FinishBlockers | Action::PutTrigger { .. }
            )
        });
    }
    panic!("combat exceeded action budget");
}

#[test]
fn exact_life_loss_observes_a_payment_and_total_combat_damage() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &OPPONENT_LOSS_OBSERVER)]);
    let attacker = Player::P1;
    let defender = attacker.other();
    for hits in [1, 2] {
        let mut game = scenario(attacker);
        put(&mut game, attacker, "Hill Giant", Zone::Battlefield);
        put(&mut game, defender, "Hill Giant", Zone::Battlefield);
        let pay_life = put(&mut game, defender, "Treasure Dredger", Zone::Battlefield);
        act(&mut game, Action::Pass);
        act(
            &mut game,
            Action::AnnounceActivate {
                card: pay_life,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.state.players[defender.index()].life, 19);
        assert_eq!(
            game.state.players[attacker.index()].cards_drawn_this_turn,
            1
        );
        assert_eq!(
            game.state.players[defender.index()].cards_drawn_this_turn,
            0
        );

        let attackers = (0..hits)
            .map(|_| put(&mut game, attacker, "Healer's Hawk", Zone::Battlefield))
            .collect::<Vec<_>>();
        declare(&mut game, &attackers);
        finish_combat(&mut game);
        assert_eq!(game.state.players[defender.index()].life, 19 - hits);
        assert_eq!(
            game.state.players[attacker.index()].cards_drawn_this_turn,
            if hits == 1 { 2 } else { 1 }
        );
    }
}

const GROUP_PLAY: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::End,
                relation: CastRelation::You,
                guard: StepGuard::Always,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileEachTopPlayUntilControllersNextEndStep],
        },
        TriggeredAbility {
            condition: TriggerCondition::CastFromExile(&TriggerCondition::SpellCastOrLandPlayedBy(
                CastRelation::Any,
            )),
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn exact_exile_permissions_follow_each_owner_and_the_granting_controllers_deadline() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &GROUP_PLAY)]);
    let controller = Player::P0;
    let opponent = controller.other();
    let mut game = scenario(controller);
    let observer = put(&mut game, controller, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut game, controller, "Shock", Zone::Library);
    let land = put(&mut game, opponent, "Mountain", Zone::Library);
    game.begin_step(Step::End);
    game.prepare_triggers();
    settle(&mut game);
    let rows = game.observe(controller).exile_permissions;
    assert_eq!(rows.len(), 2);
    for (player, card) in [(controller, spell), (opponent, land)] {
        assert!(rows.iter().any(|row| {
            row.object == game.object_ref(card)
                && row.player == player
                && row.expiry == ExilePlayExpiry::StartOfNextEndStep(controller)
        }));
    }
    let mut unplayed = game.clone();
    // An instant follows normal timing, even during this end step.
    act(&mut game, Action::AnnounceExile { card: spell });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(opponent),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[controller.index()].life, 21);

    game.finish_cleanup();
    game.begin_step(Step::Main1);
    let action = Action::PlayLand { card: land };
    let start = game.snapshot();
    let rev = game.revision();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(opponent, rev, index).unwrap();
    act(&mut game, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    settle(&mut game);
    assert_eq!(game.state.players[controller.index()].life, 22);
    indexed.restore(&start).unwrap();
    assert_eq!(
        indexed.apply_index(opponent, rev, index),
        Err(Error::StaleRevision)
    );
    let hand = put(&mut indexed, opponent, "Island", Zone::Hand);
    act(&mut indexed, Action::PlayLand { card: hand });
    settle(&mut indexed);
    assert_eq!(indexed.state.players[controller.index()].life, 21);

    unplayed.move_object(observer, Zone::Graveyard);
    unplayed.finish_cleanup();
    unplayed.begin_step(Step::End);
    assert_eq!(unplayed.observe(opponent).exile_permissions.len(), 2);
    unplayed.finish_cleanup();
    unplayed.begin_step(Step::End);
    assert!(unplayed.observe(opponent).exile_permissions.is_empty());
}

const RECENT_DEALER_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Creatures {
                filter: CreatureFilter {
                    relation: 0,
                    other: false,
                    subtype: None,
                    keyword: Keywords::NONE,
                    attacking: false,
                    tokens: None,
                    artifact: false,
                },
                qualification: DamageQualification::EnteredBattlefieldThisTurn,
            },
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn combat_damage_observer_uses_each_exact_dealers_this_turn_entry() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &RECENT_DEALER_OBSERVER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let old = put(&mut game, player, "Fanatical Firebrand", Zone::Battlefield);
    game.state.entered_this_turn = None;
    let new = put(&mut game, player, "Fanatical Firebrand", Zone::Hand);
    cast(&mut game, new, None);
    settle(&mut game);
    declare(&mut game, &[old, new]);
    finish_combat(&mut game);
    assert_eq!(game.state.players[player.other().index()].life, 18);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}
