//! BNG spell-source damage, prevention, draw restrictions and choices.
use crate::support::*;
use rustmage_core::{
    cards::{
        authored::{CardRules, one},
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

#[test]
fn spell_damage_observers_follow_a_resolved_instant_instead_of_the_prevented_spell() {
    let mut game = scenario(Q);
    let phoenix = put(&mut game, P, "Bloodfeather Phoenix", Zone::Graveyard);
    put(&mut game, Q, "Bloodfeather Phoenix", Zone::Graveyard);
    let shock = put(&mut game, Q, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(P)));
    act(&mut game, Action::Pass);
    let palm = put(&mut game, P, "Deflecting Palm", Zone::Hand);
    cast(&mut game, palm, None);
    passes(&mut game);
    let source = game.object_ref(shock);
    act(&mut game, Action::ChooseDamageSource { source });
    assert_eq!(game.object_view(palm).zone, Zone::Graveyard);
    passes(&mut game);
    assert_eq!(game.state.players[P.index()].life, 20);
    assert_eq!(game.state.players[Q.index()].life, 18);
    assert_eq!(game.state.stack.len(), 1, "only Palm damaged an opponent");
    passes(&mut game);
    assert_eq!(game.observe(P).resolution_payment.unwrap().payer, P);
    act(
        &mut game,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 1, 0, 0],
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(phoenix).zone, Zone::Battlefield);
}

const LIMIT: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::DrawLimit(1)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn draw_cap_counts_prior_draws_and_releases_only_players_without_another_limit() {
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &LIMIT)]);
    for active in [P, Q] {
        let mut game = scenario(active);
        game.draw(active.other());
        let cap = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
        assert!(game.draw_amount_prohibited(active, 2));
        assert!(!game.draw_amount_prohibited(active, 1));
        assert!(game.draws_prohibited(active.other()));
        let spell = put(&mut game, active, "Divination", Zone::Hand);
        cast(&mut game, spell, None);
        settle(&mut game);
        game.draw(active.other());
        for player in [P, Q] {
            assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
            assert_eq!(game.state.players[player.index()].library.len(), 7);
        }
        put(&mut game, P, "Narset, Parter of Veils", Zone::Battlefield);
        game.move_object(cap, Zone::Graveyard);
        for player in [P, Q] {
            game.draw(player);
        }
        assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 2);
        assert_eq!(game.state.players[Q.index()].cards_drawn_this_turn, 1);
    }
}

const NAME_GROUP: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::GrowTargetCreatureNameGroup(-3, -3)],
    ),
    ..CardRules::EMPTY
};

#[test]
fn one_target_samples_its_name_on_resolution_across_controllers_including_hexproof() {
    let _fixture = fixture_rules::activate(&[(Card::Shock, &NAME_GROUP)]);
    let mut game = scenario(P);
    let target = put(&mut game, P, "Aegis Turtle", Zone::Battlefield);
    let protected = put(&mut game, Q, "Aegis Turtle", Zone::Battlefield);
    game.state.objects[protected as usize].gained_keywords = Keywords::HEXPROOF;
    let other = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let spell = spawn(&mut game, P, Card::Shock, Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(target)));
    let mut invalid = game.clone();
    invalid.move_object(target, Zone::Exile);
    settle(&mut invalid);
    assert_eq!(stats(&invalid, protected), (0, 5));
    let before = put(&mut game, P, "Aegis Turtle", Zone::Battlefield);
    settle(&mut game);
    let after = put(&mut game, Q, "Aegis Turtle", Zone::Battlefield);
    for id in [target, protected, before] {
        assert_eq!(stats(&game, id), (-3, 2));
    }
    assert_eq!(stats(&game, after), (0, 5));
    assert_eq!(stats(&game, other), (3, 3));
    game.state.step = Step::End;
    game.give_priority();
    passes(&mut game);
    assert_eq!(stats(&game, protected), (0, 5));
}

const FIRE: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledInstantSorceryDamagesOpponent,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::damage_amount(AmountValue::DamageEventAmount)],
    }],
    ..CardRules::EMPTY
};
const DELAYED: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::damage(2),
            Instruction::TriggerWhenTargetDiesThisTurn(0),
        ],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::damage_players(PlayerSet::EventPlayer, 3)],
    )],
    ..CardRules::EMPTY
};

#[test]
fn delayed_damage_keeps_the_spell_as_source_and_the_amount_reaches_the_damaged_players_creature() {
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &FIRE), (Card::Shock, &DELAYED)]);
    let mut game = scenario(P);
    let observer = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    let victim = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let recipient = put(&mut game, Q, "Aegis Turtle", Zone::Battlefield);
    let spell = spawn(&mut game, P, Card::Shock, Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(victim)));
    passes(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(game.state.players[1].life, 20);
    game.move_object(spell, Zone::Exile);
    passes(&mut game);
    assert_eq!(game.state.players[1].life, 17);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(observer),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(recipient),
        },
    );
    let mut invalid = game.clone();
    invalid.move_object(recipient, Zone::Hand);
    settle(&mut invalid);
    assert_eq!(invalid.state.players[1].life, 17);
    settle(&mut game);
    assert_eq!(game.object_view(recipient).damage, 3);
}

const SHIELD: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::one(TargetRule::Any),
        ]),
        &[Instruction::PreventNextDamageToFirstAndDealToSecond(
            AmountValue::Stat(StatValue::Devotion(ChoiceColor::White)),
        )],
    ),
    ..CardRules::EMPTY
};

fn shield(game: &mut Game, recipient: CardId, endpoint: Target) -> CardId {
    let spell = put(game, P, "Defiant Strike", Zone::Hand);
    announce(game, spell, &[Target::Card(recipient), endpoint]);
    spell
}

fn damage(game: &mut Game, dealer: CardId, recipient: CardId, amount: i128, preventable: bool) {
    game.apply_damage_batch(&[DamageEvent {
        source: game.damage_source(dealer),
        target: Target::Card(recipient),
        amount,
        combat: false,
        preventable,
    }]);
    game.advance_replacements(true);
}

#[test]
fn finite_prevention_tracks_each_target_independently_and_does_not_retarget_after_resolution() {
    let _fixture =
        fixture_rules::activate(&[(Card::from_name("Defiant Strike").unwrap(), &SHIELD)]);
    let mut game = scenario(P);
    let friend = put(&mut game, P, "Aegis Turtle", Zone::Battlefield);
    let foe = put(&mut game, Q, "Aegis Turtle", Zone::Battlefield);
    let devotion = put(
        &mut game,
        P,
        "Knight of the White Orchid",
        Zone::Battlefield,
    );
    let dealer = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let spell = shield(&mut game, friend, Target::Card(foe));
    let mut invalid = game.clone();
    invalid.move_object(friend, Zone::Exile);
    settle(&mut invalid);
    assert!(invalid.observe(P).prevention_damage_shields.is_empty());
    let mut second = game.clone();
    second.move_object(foe, Zone::Exile);
    settle(&mut second);
    damage(&mut second, dealer, friend, 3, true);
    assert_eq!(second.object_view(friend).damage, 1);
    settle(&mut game);
    let row = game.observe(P).prevention_damage_shields[0];
    assert_eq!(row.recipient, game.object_ref(friend));
    assert_eq!(
        row.mandatory_target.unwrap().object,
        Some(game.object_ref(foe))
    );
    let mut blink = game.clone();
    blink.move_object(foe, Zone::Exile);
    blink.move_object(foe, Zone::Battlefield);
    damage(&mut blink, dealer, friend, 1, true);
    assert_eq!(blink.object_view(friend).damage, 0);
    assert_eq!(blink.object_view(foe).damage, 0);
    game.move_object(spell, Zone::Exile);
    game.move_object(devotion, Zone::Graveyard);
    game.state.objects[foe as usize].gained_keywords = Keywords::HEXPROOF;
    damage(&mut game, dealer, friend, 1, false);
    assert_eq!(game.object_view(friend).damage, 1);
    assert_eq!(game.object_view(foe).damage, 0);
    damage(&mut game, dealer, friend, 1, true);
    assert_eq!(game.object_view(foe).damage, 1);
    damage(&mut game, foe, friend, 3, true);
    assert_eq!(game.object_view(friend).damage, 3);
    assert_eq!(game.object_view(foe).damage, 2);
    assert!(game.observe(P).prevention_damage_shields.is_empty());
}

#[test]
fn finite_shield_can_hit_the_protected_creature_and_prevent_its_own_follow_up() {
    let _fixture =
        fixture_rules::activate(&[(Card::from_name("Defiant Strike").unwrap(), &SHIELD)]);
    let mut game = scenario(P);
    let friend = put(&mut game, P, "Aegis Turtle", Zone::Battlefield);
    let dealer = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    shield(&mut game, friend, Target::Player(Q));
    settle(&mut game);
    assert!(game.observe(P).prevention_damage_shields.is_empty());
    put(
        &mut game,
        P,
        "Knight of the White Orchid",
        Zone::Battlefield,
    );
    shield(&mut game, friend, Target::Card(friend));
    settle(&mut game);
    damage(&mut game, dealer, friend, 1, true);
    assert_eq!(game.object_view(friend).damage, 1);
    assert!(game.observe(P).prevention_damage_shields.is_empty());
}

#[path = "support/bng_choice.rs"]
mod choices;

fn activate(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

#[test]
fn sacrifice_x_activation_locks_graveyard_targets_before_its_distinct_payments() {
    let _fixture = fixture_rules::activate(&[(Card::HillGiant, &choices::RETURN_X)]);
    let mut game = scenario(P);
    let source = spawn(&mut game, P, Card::HillGiant, Zone::Battlefield);
    let cost_a = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let cost_b = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let target_a = put(&mut game, P, "Aegis Turtle", Zone::Graveyard);
    let target_b = put(&mut game, P, "Serra Angel", Zone::Graveyard);
    let foreign = put(&mut game, Q, "Bear Cub", Zone::Graveyard);
    put(&mut game, P, "Bear Cub", Zone::Graveyard);
    game.state.players[P.index()].mana = [0, 0, 2, 0, 0, 3];
    let before = game.snapshot();
    act(&mut game, activate(source));
    assert_eq!(
        game.x_choice().unwrap().intervals,
        [XInterval {
            minimum: 0,
            maximum: 2
        }]
    );
    reject(&mut game, Action::ChooseX { value: 3 });
    act(&mut game, Action::ChooseX { value: 2 });
    let target = |id| Action::ChooseTarget {
        target: Target::Card(id),
    };
    reject(&mut game, target(foreign));
    reject(&mut game, target(cost_a));
    act(&mut game, target(target_a));
    reject(&mut game, target(target_a));
    reject(&mut game, Action::FinishTargets);
    act(&mut game, target(target_b));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    let cost = |id| Action::ChooseAdditionalCost {
        object: game.object_ref(id),
    };
    let (self_cost, first, second) = (cost(source), cost(cost_a), cost(cost_b));
    if matches!(game.state.pending, Pending::CastCosts { .. }) {
        choose(&mut game, |a| matches!(a, Action::ChooseCastCost { .. }));
    }
    reject(&mut game, self_cost);
    act(&mut game, first.clone());
    reject(&mut game, first);
    assert!(game.observe(Q).additional_cost.is_none());
    assert_eq!(game.object_view(cost_a).zone, Zone::Battlefield);
    act(&mut game, second);
    assert_eq!(game.state.players[0].mana, [0; 6]);
    assert_eq!(game.state.stack[0].x, Some(2));
    assert!(game.object_view(source).tapped);
    for id in [cost_a, cost_b] {
        assert_eq!(game.object_view(id).zone, Zone::Graveyard);
    }
    game.move_object(target_b, Zone::Exile);
    settle(&mut game);
    assert_eq!(game.object_view(target_a).zone, Zone::Battlefield);
    assert_eq!(game.object_view(target_b).zone, Zone::Exile);
    game.restore(&before).unwrap();
    assert_eq!(game.snapshot(), before);
}

#[test]
fn sacrifice_x_activation_can_pay_zero_and_cannot_spend_a_required_donor_twice() {
    let _fixture = fixture_rules::activate(&[(Card::HillGiant, &choices::RETURN_X)]);
    let mut game = scenario(P);
    let source = spawn(&mut game, P, Card::HillGiant, Zone::Battlefield);
    game.state.players[0].mana = [0, 0, 2, 0, 0, 2];
    reject(&mut game, activate(source));
    let skirk = put(&mut game, P, "Skirk Prospector", Zone::Battlefield);
    put(&mut game, P, "Serra Angel", Zone::Graveyard);
    // This mana ability requires a sacrifice choice at priority. Its donor
    // becomes an eligible target but cannot also pay the activation cost.
    reject(&mut game, activate(source));
    let object = game.object_ref(skirk);
    choose(
        &mut game,
        |a| matches!(a, Action::AnnounceMana { card, .. } if *card == skirk),
    );
    act(&mut game, Action::ChooseAdditionalCost { object });
    if game.object_view(skirk).zone == Zone::Battlefield {
        pay(&mut game);
    }
    assert_eq!(game.object_view(skirk).zone, Zone::Graveyard);
    assert_eq!(game.state.players[0].mana, [0, 0, 2, 1, 0, 2]);
    act(&mut game, activate(source));
    assert_eq!(
        game.x_choice().unwrap().intervals,
        [XInterval {
            minimum: 0,
            maximum: 0
        }]
    );
    reject(&mut game, Action::ChooseX { value: 1 });
    let mut zero = scenario(P);
    let source = spawn(&mut zero, P, Card::HillGiant, Zone::Battlefield);
    zero.state.players[0].mana = [0, 0, 2, 0, 0, 3];
    act(&mut zero, activate(source));
    act(&mut zero, Action::ChooseX { value: 0 });
    if zero.legal_actions().contains(&Action::FinishTargets) {
        act(&mut zero, Action::FinishTargets);
    }
    pay(&mut zero);
    settle(&mut zero);
    assert_eq!(zero.state.players[0].mana, [0; 6]);
    assert!(zero.object_view(source).tapped);
}

#[test]
fn sacrifice_activation_quantity_is_limited_by_the_smaller_group_on_wide_boards() {
    let _fixture = fixture_rules::activate(&[(Card::HillGiant, &choices::RETURN_X)]);
    for (costs, targets) in [(40, 171), (171, 40)] {
        let mut game = scenario(P);
        let source = spawn(&mut game, P, Card::HillGiant, Zone::Battlefield);
        for _ in 0..costs {
            put(&mut game, P, "Bear Cub", Zone::Battlefield);
        }
        for _ in 0..targets {
            put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
        }
        act(&mut game, activate(source));
        assert_eq!(
            game.x_choice().unwrap().intervals,
            [XInterval {
                minimum: 0,
                maximum: 40
            }]
        );
        check_numeric_proposal(&game, Action::ChooseX { value: 40 }, true);
        check_numeric_proposal(&game, Action::ChooseX { value: 41 }, false);
    }
}

fn assign(object: ObjectRef, pile: BattlefieldPile) -> Action {
    Action::AssignBattlefieldPile { object, pile }
}

#[test]
fn public_piles_start_with_the_caster_and_draw_two_indices_only_after_every_assignment() {
    let _fixture = fixture_rules::activate(&[(Card::Shock, &choices::PARTITION)]);
    let mut game = scenario(Q);
    let mut seats = [[0; 3]; 2];
    for actor in [P, Q] {
        seats[actor.index()] = ["Bear Cub", "Forest", "Grizzly Bears"]
            .map(|name| put(&mut game, actor, name, Zone::Battlefield));
    }
    act(&mut game, Action::Pass);
    let spell = spawn(&mut game, P, Card::Shock, Zone::Hand);
    cast(&mut game, spell, None);
    passes(&mut game);
    let initial = game.state.rng;
    let outside = game.object_ref(seats[1][0]);
    reject(&mut game, assign(outside, BattlefieldPile::First));
    let mut expected = initial;
    let selected = [expected.below(3) as usize, expected.below(3) as usize];
    for player in [P, Q] {
        for (index, pile) in BattlefieldPile::ALL.into_iter().enumerate() {
            assert_eq!(game.actor(), Some(player));
            assert_eq!(game.state.rng, initial);
            let view = game.observe(P).sacrifice_piles.unwrap();
            assert_eq!(game.observe(Q).sacrifice_piles, Some(view.clone()));
            assert_eq!(view.controller, P);
            assert_eq!(view.remaining[player.index()].len(), 3 - index);
            if player == Q {
                assert!(view.remaining[0].is_empty());
                for (group, id) in view.piles[0].iter().zip(seats[0]) {
                    assert_eq!(group, &[game.object_ref(id)]);
                    assert_eq!(game.object_view(id).zone, Zone::Battlefield);
                }
            }
            let object = game.object_ref(seats[player.index()][index]);
            let action = assign(object, pile);
            let saved = game.snapshot();
            let slot = game
                .legal_actions()
                .iter()
                .position(|candidate| candidate == &action)
                .unwrap();
            let mut indexed = game.clone();
            indexed
                .apply_index(player, indexed.revision(), slot)
                .unwrap();
            act(&mut game, action.clone());
            assert_eq!(indexed.snapshot(), game.snapshot());
            game.restore(&saved).unwrap();
            assert_eq!(game.snapshot(), saved);
            act(&mut game, action.clone());
            if index < 2 {
                reject(&mut game, action);
            }
        }
    }
    assert_eq!(game.state.rng, expected);
    assert!(game.observe(P).sacrifice_piles.is_none());
    for (cohort, chosen) in seats.into_iter().zip(selected) {
        for (index, id) in cohort.into_iter().enumerate() {
            assert_eq!(
                game.object_view(id).zone,
                if index == chosen {
                    Zone::Graveyard
                } else {
                    Zone::Battlefield
                }
            );
        }
    }
}

#[test]
fn random_piles_can_be_empty_and_sacrifice_limits_apply_to_the_actual_batch() {
    let _fixture = fixture_rules::activate(&[(Card::Shock, &choices::PARTITION)]);
    for scenario_kind in 0..3 {
        let mut game = scenario(P);
        let spell = spawn(&mut game, P, Card::Shock, Zone::Hand);
        let mut board = Vec::new();
        if scenario_kind != 0 {
            board.push(put(&mut game, Q, "Bear Cub", Zone::Battlefield));
            if scenario_kind == 2 {
                let protector = put(
                    &mut game,
                    Q,
                    "Tamiyo, Collector of Tales",
                    Zone::Battlefield,
                );
                game.set_counters(protector, Counters::of(CounterKind::Loyalty, 5));
                board.push(protector);
            }
        }
        cast(&mut game, spell, None);
        passes(&mut game);
        if board.is_empty() {
            assert_eq!(game.state.pending, Pending::Priority);
            continue;
        }
        let mut predicted = game.state.rng;
        predicted.below(3);
        let index = predicted.below(3) as usize;
        for offset in 0..3 {
            let mut branch = game.clone();
            let pile = BattlefieldPile::ALL[(index + offset) % 3];
            for &id in &board {
                let object = branch.object_ref(id);
                assert_eq!(branch.actor(), Some(Q));
                act(&mut branch, assign(object, pile));
            }
            for &id in &board {
                assert_eq!(
                    branch.object_view(id).zone,
                    if offset == 0 && scenario_kind == 1 {
                        Zone::Graveyard
                    } else {
                        Zone::Battlefield
                    }
                );
            }
            assert_eq!(branch.state.rng, predicted);
        }
    }
}

#[test]
fn face_down_permanents_can_be_assigned_without_showing_their_underlying_card() {
    const MANIFEST: CardRules = CardRules {
        effect: Effect::Spell(TargetPlan::NONE, &[Instruction::ManifestLibraryTop]),
        ..CardRules::EMPTY
    };
    let opt = Card::from_name("Opt").unwrap();
    let _fixture = fixture_rules::activate(&[(Card::Shock, &choices::PARTITION), (opt, &MANIFEST)]);
    let mut game = scenario(P);
    let card = put(&mut game, P, "Grizzly Bears", Zone::Library);
    let spell = spawn(&mut game, P, opt, Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    let other = put(&mut game, Q, "Forest", Zone::Battlefield);
    let spell = spawn(&mut game, P, Card::Shock, Zone::Hand);
    cast(&mut game, spell, None);
    passes(&mut game);
    let object = game.object_ref(card);
    act(&mut game, assign(object, BattlefieldPile::Third));
    let public = game.observe(Q);
    assert_eq!(public.face_down_permanents[0].underlying, None);
    assert!(game.observe(P).face_down_permanents[0].underlying.is_some());
    assert_eq!(public.sacrifice_piles.unwrap().piles[0][2], [object]);
    let object = game.object_ref(other);
    act(&mut game, assign(object, BattlefieldPile::First));
    assert_eq!(game.state.pending, Pending::Priority);
}

#[test]
fn sacrifice_count_activation_can_auto_pay_mana_without_choosing_the_creature() {
    let _fixture = fixture_rules::activate(&[(Card::HillGiant, &choices::RETURN_X)]);
    let mut game = scenario(P);
    game.state.players[0].mana = [0; 6];
    let source = spawn(&mut game, P, Card::HillGiant, Zone::Battlefield);
    let target = put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
    let donor = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    for _ in 0..5 {
        put(&mut game, P, "Swamp", Zone::Battlefield);
    }
    act(&mut game, activate(source));
    act(&mut game, Action::ChooseX { value: 1 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    let view = game.observe(P);
    assert!(view.payment_request.is_some());
    let result = game
        .auto_pay_mana(
            P,
            game.revision(),
            view.attempt.unwrap().attempt_id,
            &AutoTapOptions::default(),
        )
        .unwrap();
    assert!(
        matches!(
            result.status,
            AutoTapStatus::Paid | AutoTapStatus::Completed
        ),
        "{result:?}"
    );
    assert_eq!(
        result
            .actions
            .iter()
            .filter(|action| matches!(action, Action::TapMana { .. }))
            .count(),
        5
    );
    assert_eq!(game.object_view(donor).zone, Zone::Battlefield);
    if matches!(game.state.pending, Pending::CastCosts { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::ChooseCastCost { .. })
        });
    }
    let object = game.object_ref(donor);
    act(&mut game, Action::ChooseAdditionalCost { object });
    settle(&mut game);
    assert_eq!(game.object_view(donor).zone, Zone::Graveyard);
    assert_eq!(game.object_view(target).zone, Zone::Battlefield);
}

#[test]
fn simultaneous_sources_share_one_limit_and_the_prevented_total_is_one_new_spell_hit() {
    let _fixture = fixture_rules::activate(&[
        (Card::from_name("Defiant Strike").unwrap(), &SHIELD),
        (Card::GrizzlyBears, &FIRE),
    ]);
    let mut game = scenario(P);
    let friend = put(&mut game, P, "Aegis Turtle", Zone::Battlefield);
    let lifelink = put(&mut game, P, "Radiant Scrollwielder", Zone::Battlefield);
    put(&mut game, P, "Savannah Lions", Zone::Battlefield);
    let observer = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    let vampire = put(&mut game, Q, "Vampire Nighthawk", Zone::Battlefield);
    let foe = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    shield(&mut game, friend, Target::Player(Q));
    settle(&mut game);
    game.move_object(lifelink, Zone::Hand);
    let events = [vampire, foe].map(|id| DamageEvent {
        source: game.damage_source(id),
        target: Target::Card(friend),
        amount: 1,
        combat: true,
        preventable: true,
    });
    game.apply_damage_batch(&events);
    game.advance_replacements(true);
    let order = game
        .observe(P)
        .replacement_choice
        .unwrap()
        .damage_event_order;
    let index = order
        .iter()
        .find(|row| row.event.source.object == vampire)
        .unwrap()
        .index;
    act(&mut game, Action::ChooseDamageEvent { index });
    assert_eq!(game.object_view(friend).damage, 0);
    assert_eq!(
        (game.state.players[0].life, game.state.players[1].life),
        (22, 18)
    );
    assert!(game.observe(P).prevention_damage_shields.is_empty());
    game.prepare_triggers();
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(foe),
        },
    );
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(game.state.stack[0].source.unwrap().id, observer);
    settle(&mut game);
    assert_eq!(game.object_view(foe).damage, 2);
}

#[test]
fn delayed_instant_damage_transforms_a_channeler_that_arrived_after_the_initial_hit() {
    let _fixture = fixture_rules::activate(&[(Card::Shock, &DELAYED)]);
    let mut game = scenario(P);
    let victim = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let spell = spawn(&mut game, P, Card::Shock, Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(victim)));
    passes(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(game.state.stack.len(), 1);
    let observer = put(&mut game, P, "Flame Channeler", Zone::Battlefield);
    settle(&mut game);
    assert_eq!(game.state.players[1].life, 17);
    assert_eq!(
        game.object_view(observer).card,
        Card::from_name("Embodiment of Flame").unwrap()
    );
}

#[test]
fn delayed_spell_damage_keeps_lifelink_at_departure_even_if_the_grant_changes() {
    let _fixture = fixture_rules::activate(&[(Card::Shock, &DELAYED)]);
    for (at_cast, at_resolution) in [(true, false), (false, true), (true, true)] {
        let mut game = scenario(P);
        let victim = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
        let grant = put(
            &mut game,
            P,
            "Soulfire Grand Master",
            if at_cast {
                Zone::Battlefield
            } else {
                Zone::Hand
            },
        );
        let spell = spawn(&mut game, P, Card::Shock, Zone::Hand);
        cast(&mut game, spell, Some(Target::Card(victim)));
        if !at_resolution {
            game.move_object(grant, Zone::Hand);
        } else if !at_cast {
            game.move_object(grant, Zone::Battlefield);
        }
        passes(&mut game);
        assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
        assert_eq!(game.state.stack.len(), 1);
        assert_eq!(
            game.state.players[0].life,
            if at_resolution { 22 } else { 20 }
        );
        if at_resolution {
            game.move_object(grant, Zone::Hand);
        }
        settle(&mut game);
        assert_eq!(game.state.players[1].life, 17);
        assert_eq!(
            game.state.players[0].life,
            if at_resolution { 25 } else { 20 }
        );
    }
}

#[test]
fn a_delayed_adventure_hit_keeps_the_instants_grants_after_exile() {
    let front = Card::from_name("Frolicking Familiar").unwrap();
    let inset = front.adventure_spell().unwrap();
    let _fixture = fixture_rules::activate(&[(inset, &DELAYED)]);
    let mut game = scenario(P);
    let victim = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let spell = spawn(&mut game, P, front, Zone::Hand);
    act(&mut game, Action::AnnounceAdventure { card: spell });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(victim),
        },
    );
    pay(&mut game);
    let grant = put(&mut game, P, "Soulfire Grand Master", Zone::Battlefield);
    passes(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Exile);
    assert_eq!(game.state.players[0].life, 22);
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(game.state.stack[0].source.unwrap().card, inset);
    game.move_object(grant, Zone::Hand);
    settle(&mut game);
    assert_eq!(
        (game.state.players[0].life, game.state.players[1].life),
        (25, 17)
    );
}
