//! Spell payment follows the selected objects, including after a copy.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const fn additional(kind: EffectChoiceKind, kinds: u8) -> AdditionalCost {
    AdditionalCost {
        kind,
        filter: SacrificeFilter {
            keywords: Keywords::NONE,
            source_only: false,
            kinds,
            nonland: false,
            other: false,
            tokens: None,
            artifact_enchantment_or_token: false,
            subtype: None,
        },
    }
}

const COPY: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Spell),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: false,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    ..CardRules::EMPTY
};

const fn permanent(kinds: u8, tapped: bool) -> TargetRule {
    TargetRule::Object {
        zone: TargetZone::Battlefield,
        kinds,
        relation: -1,
        other: false,
        nonland: false,
        tapped,
        min_mana: 0,
        max_mana: u32::MAX,
    }
}

fn copy_spell(game: &mut Game, p: Player, spell: CardId) {
    let copy = spawn(game, p, Card::Shock, Zone::Hand);
    cast(game, copy, Some(Target::Spell(spell)));
    act(game, Action::Pass);
    act(game, Action::Pass);
    assert!(game.state.stack.last().unwrap().is_copy);
}

fn owned(game: &mut Game, action: Action) {
    let saved = game.snapshot();
    let mut indexed = game.clone();
    let slot = game
        .legal_actions()
        .iter()
        .position(|a| a == &action)
        .unwrap();
    indexed
        .apply_index(game.actor().unwrap(), game.revision(), slot)
        .unwrap();
    act(game, action.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
}

fn select(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}

fn additional_choice(object: ObjectRef) -> Action {
    Action::ChooseAdditionalCost { object }
}

fn choose_payment(game: &mut Game, clause: CastCostClause) {
    let player = game.actor().unwrap();
    let index = game
        .observe(player)
        .cast_costs
        .unwrap()
        .clauses
        .iter()
        .position(|row| row.clause == clause && !row.paid)
        .unwrap();
    act(
        game,
        Action::ChooseCastCost {
            clause: index as u16,
        },
    );
}

const TAP: CardRules = CardRules {
    effect: Effect::Spell(
        one(permanent(1, true)),
        &[
            Instruction::Exile,
            Instruction::PutCountersOnEventPermanent {
                kind: CounterKind::PlusOne,
                amount: 1,
            },
        ],
    ),
    extras: &CardExtras {
        additional_cost: Some(additional(EffectChoiceKind::TapPermanents(1), 1)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn paid_tap_is_an_untargeted_exact_object_and_a_copy_keeps_it() {
    let _scope = fixture_rules::activate(&[(Card::Divination, &TAP), (Card::Shock, &COPY)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let spell = spawn(&mut game, p, Card::Divination, Zone::Hand);
    let payer = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    game.state.objects[payer as usize].summoning_sick = true;
    game.state.objects[payer as usize].gained_keywords = Keywords::PROTECTION_BLUE;
    let target = spawn(&mut game, p.other(), Card::HillGiant, Zone::Battlefield);
    let exact = game.object_ref(payer);
    let start = Action::AnnounceCast { card: spell };
    reject(&mut game, start.clone());
    game.state.objects[target as usize].tapped = true;
    let mut no_payer = game.clone();
    no_payer.state.objects[payer as usize].tapped = true;
    reject(&mut no_payer, start.clone());
    act(&mut game, start);
    act(&mut game, select(target));
    let foreign = game.object_ref(target);
    reject(&mut game, additional_choice(foreign));
    owned(&mut game, additional_choice(exact));
    assert!(!game.object_view(payer).tapped);
    pay(&mut game);
    assert!(game.object_view(payer).tapped);
    assert_eq!(game.state.stack[0].targets.len(), 1);
    assert_eq!(
        game.state.stack[0].event_object.as_ref().unwrap().object,
        exact
    );

    let mut departed = game.clone();
    departed.move_object(payer, Zone::Exile);
    departed.move_object(payer, Zone::Battlefield);
    settle(&mut departed);
    assert_eq!(departed.counter_count(payer, CounterKind::PlusOne), 0);
    assert_eq!(departed.object_view(target).zone, Zone::Exile);

    let mut untapped = game.clone();
    untapped.state.objects[target as usize].tapped = false;
    settle(&mut untapped);
    assert_eq!(untapped.counter_count(payer, CounterKind::PlusOne), 0);
    assert!(untapped.on_battlefield(target));

    copy_spell(&mut game, p, spell);
    assert_eq!(
        game.state
            .stack
            .last()
            .unwrap()
            .event_object
            .as_ref()
            .unwrap()
            .object,
        exact
    );
    game.record_control(exact, p.other(), None);
    settle(&mut game);
    // The first resolution exiles the only target, invalidating the original.
    assert_eq!(game.counter_count(payer, CounterKind::PlusOne), 1);
    assert_eq!(game.object_view(target).zone, Zone::Exile);
}

const REVEAL: CardRules = CardRules {
    effect: Effect::Spell(
        one(permanent(1 | 64, false)),
        &[Instruction::DamageScaled(
            AmountValue::ChosenCostCreaturePower,
        )],
    ),
    extras: &CardExtras {
        additional_cost: Some(additional(EffectChoiceKind::RevealCreatureCard, 1)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn hand_only_reveal_is_private_until_committed_and_uses_the_revealed_cards_power() {
    let _scope = fixture_rules::activate(&[(Card::Divination, &REVEAL), (Card::Shock, &COPY)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let spell = spawn(&mut game, p, Card::Divination, Zone::Hand);
    let ally = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    let victim = spawn(&mut game, p.other(), Card::HillGiant, Zone::Battlefield);
    game.state.objects[victim as usize].counters.plus_one = 5;
    let hidden = spawn(&mut game, p, Card::Forest, Zone::Hand);
    let foreign = spawn(&mut game, p.other(), Card::GrizzlyBears, Zone::Hand);
    let start = Action::AnnounceCast { card: spell };
    reject(&mut game, start.clone());
    let payer = spawn(&mut game, p, Card::GrizzlyBears, Zone::Hand);
    let exact = game.object_ref(payer);
    act(&mut game, start);
    act(&mut game, select(victim));
    pay(&mut game);
    choose_payment(&mut game, CastCostClause::Additional);
    for invalid in [ally, victim, foreign, hidden] {
        let choice = additional_choice(game.object_ref(invalid));
        reject(&mut game, choice);
    }
    assert!(game.observe(p.other()).additional_cost.is_none());
    assert!(!game.observe(p.other()).known_hand.contains(&exact));
    assert_eq!(game.observe(p).additional_cost.unwrap().candidates, [exact]);
    owned(&mut game, additional_choice(exact));
    assert!(game.observe(p.other()).known_hand.contains(&exact));
    assert_eq!(game.object_view(payer).zone, Zone::Hand);
    assert!(
        !game
            .observe(p.other())
            .objects
            .iter()
            .any(|o| o.id == hidden)
    );
    copy_spell(&mut game, p, spell);
    // The original and copy refer only to the paid incarnation. A move
    // back from a public graveyard independently reveals the new object.
    for (zone, visible) in [(Zone::Graveyard, true), (Zone::Library, false)] {
        let mut branch = game.clone();
        branch.move_object(payer, zone);
        branch.move_object(payer, Zone::Hand);
        let returned = branch.object_ref(payer);
        assert_ne!(returned, exact);
        let view = branch.observe(p.other());
        assert!(!view.known_hand.contains(&exact));
        assert_eq!(view.known_hand.contains(&returned), visible);
        assert_eq!(
            view.objects.iter().any(|object| object.id == payer),
            visible
        );
        for item in &view.stack {
            assert_eq!(item.event_object.as_ref().unwrap().object, exact);
        }
        settle(&mut branch);
        assert_eq!(branch.object_view(victim).damage, 4);
    }
}

const DISCARD: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Player {
                opponent_only: false,
            }),
            TargetSpec {
                rule: permanent(1 | 64, false),
                min: 0,
                max: 1,
            },
        ]),
        &[
            Instruction::DrawScaled(PlayerSet::Targeted, AmountValue::ChosenX),
            Instruction::SelectGroup(1),
            Instruction::DamageScaled(AmountValue::ChosenX),
        ],
    ),
    extras: &CardExtras {
        additional_cost: Some(additional(EffectChoiceKind::DiscardXCards(None), 0)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn choose_owner(game: &mut Game, p: Player) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Player(p),
        },
    );
}

#[test]
fn spell_nonmana_x_is_bounded_by_payment_with_independent_damage_target_and_copy() {
    let _scope = fixture_rules::activate(&[(Card::Divination, &DISCARD), (Card::Shock, &COPY)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let spell = spawn(&mut game, p, Card::Divination, Zone::Hand);
    let victim = spawn(&mut game, p.other(), Card::HillGiant, Zone::Battlefield);
    game.state.objects[victim as usize].counters.plus_one = 4;
    let costs =
        [Card::GrizzlyBears, Card::Forest].map(|card| spawn(&mut game, p, card, Zone::Hand));
    let [first, second] = costs.map(|id| game.object_ref(id));
    let foreign = spawn(&mut game, p.other(), Card::GrizzlyBears, Zone::Hand);
    let other = game.object_ref(foreign);
    let start = Action::AnnounceCast { card: spell };
    game.state.players[p.index()].mana = [0, 1, 0, 0, 0, 1];
    reject(&mut game, start.clone());
    game.state.players[p.index()].mana[5] = 2;
    act(&mut game, start);
    assert_eq!(
        game.x_choice().unwrap().intervals,
        [XInterval {
            minimum: 0,
            maximum: 2
        }]
    );
    reject(&mut game, Action::ChooseX { value: 3 });
    let mut zero = game.clone();
    act(&mut zero, Action::ChooseX { value: 0 });
    choose_owner(&mut zero, p);
    act(&mut zero, Action::FinishTargets);
    pay(&mut zero);
    assert_eq!(zero.state.stack.last().unwrap().x, Some(0));
    settle(&mut zero);
    assert_eq!(zero.state.players[p.index()].cards_drawn_this_turn, 0);
    assert_eq!(zero.state.players[p.index()].cards_discarded_this_turn, 0);

    owned(&mut game, Action::ChooseX { value: 2 });
    choose_owner(&mut game, p.other());
    act(&mut game, select(victim));
    pay(&mut game);
    choose_payment(&mut game, CastCostClause::Additional);
    reject(&mut game, additional_choice(other));
    owned(&mut game, additional_choice(first));
    assert_eq!(game.object_view(first.card).zone, Zone::Hand);
    assert!(game.observe(p.other()).additional_cost.is_none());
    assert!(
        !game
            .observe(p.other())
            .objects
            .iter()
            .any(|object| object.id == first.card)
    );
    reject(&mut game, additional_choice(first));
    let mut stale = game.clone();
    stale.move_object(second.card, Zone::Library);
    stale.move_object(second.card, Zone::Hand);
    reject(&mut stale, additional_choice(second));
    owned(&mut game, additional_choice(second));
    assert!(
        costs
            .into_iter()
            .all(|id| game.object_view(id).zone == Zone::Graveyard)
    );
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    let item = game.state.stack.last().unwrap();
    assert_eq!(item.mana_value(), 3);
    assert_eq!(item.x, Some(2));
    assert_eq!(item.paid_additional_cost.as_ref().unwrap().selected, 2);

    let mut missing = game.clone();
    missing.move_object(victim, Zone::Exile);
    settle(&mut missing);
    assert_eq!(
        missing.state.players[p.other().index()].cards_drawn_this_turn,
        2
    );

    game.state.players[p.index()].mana[3] = 1;
    copy_spell(&mut game, p, spell);
    assert_eq!(game.state.stack.last().unwrap().x, Some(2));
    settle(&mut game);
    assert_eq!(game.object_view(victim).damage, 4);
    assert_eq!(
        game.state.players[p.other().index()].cards_drawn_this_turn,
        4
    );
    assert_eq!(game.state.players[p.index()].cards_discarded_this_turn, 2);
}

#[test]
fn discard_x_funding_handles_a_large_hand_and_no_other_cards() {
    let _scope = fixture_rules::activate(&[(Card::Divination, &DISCARD)]);
    for count in [0, 40] {
        let p = Player::P0;
        let mut game = scenario(p);
        let spell = spawn(&mut game, p, Card::Divination, Zone::Hand);
        for _ in 0..count {
            spawn(&mut game, p, Card::Forest, Zone::Hand);
        }
        act(&mut game, Action::AnnounceCast { card: spell });
        assert_eq!(
            game.x_choice().unwrap().intervals,
            [XInterval {
                minimum: 0,
                maximum: count
            }]
        );
        reject(&mut game, Action::ChooseX { value: count + 1 });
    }
}

#[test]
fn waiving_the_mana_cost_preserves_a_nonmana_x_and_payment_without_damage() {
    const FREE: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::FreeHandCast],
        }],
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[(Card::Divination, &DISCARD), (Card::HillGiant, &FREE)]);
    let p = Player::P1;
    let mut game = scenario(p);
    game.state.players[p.index()].mana = [0; 6];
    spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let spell = spawn(&mut game, p, Card::Divination, Zone::Hand);
    let discard = spawn(&mut game, p, Card::Forest, Zone::Hand);
    let exact = game.object_ref(discard);
    act(
        &mut game,
        Action::AnnounceFree {
            card: spell,
            face: CastFace::Normal,
            flash_surcharge: false,
        },
    );
    act(&mut game, Action::ChooseX { value: 1 });
    choose_owner(&mut game, p);
    act(&mut game, Action::FinishTargets);
    pay(&mut game);
    choose_payment(&mut game, CastCostClause::Additional);
    act(&mut game, additional_choice(exact));
    settle(&mut game);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 1);
}

const EXILE_X: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::DamageScaled(AmountValue::ChosenX)],
    ),
    extras: &CardExtras {
        additional_cost: Some(additional(EffectChoiceKind::ExileXGraveyardCards, 1)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn graveyard_x_counts_only_payable_cards_and_survives_a_copy() {
    let _scope = fixture_rules::activate(&[(Card::Divination, &EXILE_X), (Card::Shock, &COPY)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let spell = spawn(&mut game, p, Card::Divination, Zone::Hand);
    let victim = spawn(&mut game, p.other(), Card::HillGiant, Zone::Battlefield);
    game.state.objects[victim as usize].counters.plus_one = 3;
    let costs = [Card::HillGiant, Card::GrizzlyBears]
        .map(|card| spawn(&mut game, p, card, Zone::Graveyard));
    let foreign = spawn(&mut game, p.other(), Card::GrizzlyBears, Zone::Graveyard);
    let wrong = spawn(&mut game, p, Card::Forest, Zone::Graveyard);
    let [a, b, c, d] = [costs[0], costs[1], foreign, wrong].map(|id| game.object_ref(id));
    act(&mut game, Action::AnnounceCast { card: spell });
    assert_eq!(
        game.x_choice().unwrap().intervals,
        [XInterval {
            minimum: 0,
            maximum: 2
        }]
    );
    reject(&mut game, Action::ChooseX { value: 3 });
    let mut zero = game.clone();
    act(&mut zero, Action::ChooseX { value: 0 });
    act(&mut zero, select(victim));
    pay(&mut zero);
    settle(&mut zero);
    assert_eq!(zero.object_view(victim).damage, 0);
    assert_eq!(zero.object_view(a.card).zone, Zone::Graveyard);
    owned(&mut game, Action::ChooseX { value: 2 });
    act(&mut game, select(victim));
    open_group(&mut game);
    reject(&mut game, additional_choice(c));
    reject(&mut game, additional_choice(d));
    owned(&mut game, additional_choice(a));
    reject(&mut game, additional_choice(a));
    assert_eq!(game.object_view(a.card).zone, Zone::Graveyard);
    owned(&mut game, additional_choice(b));
    close_group(&mut game);
    for id in costs {
        assert_eq!(game.object_view(id).zone, Zone::Exile);
    }
    assert_eq!(game.state.stack.last().unwrap().mana_value(), 3);
    copy_spell(&mut game, p, spell);
    assert_eq!(game.state.stack.last().unwrap().x, Some(2));
    settle(&mut game);
    assert_eq!(game.object_view(victim).damage, 4);
}

fn open_group(game: &mut Game) {
    for _ in 0..4 {
        let actions = game.legal_actions();
        if actions
            .iter()
            .any(|a| matches!(a, Action::ChooseAdditionalCost { .. }))
        {
            return;
        }
        if actions
            .iter()
            .any(|a| matches!(a, Action::ChooseCastCost { .. }))
        {
            choose_payment(game, CastCostClause::Additional);
        } else if actions.contains(&Action::BeginOrderedCosts) {
            act(game, Action::BeginOrderedCosts);
        } else {
            pay(game);
        }
    }
    panic!("missing additional-cost payment");
}

fn close_group(game: &mut Game) {
    while game.state.announcing.is_some() {
        if game
            .legal_actions()
            .iter()
            .any(|a| matches!(a, Action::ChooseCastCost { .. }))
        {
            choose_payment(game, CastCostClause::Mana);
        } else {
            pay(game);
        }
    }
}

const DISCARD_PAIR: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GainLife(PlayerSet::Controller, 1)],
    ),
    extras: &CardExtras {
        additional_cost: Some(additional(
            EffectChoiceKind::DiscardTwoIncludingSubtype("Island"),
            0,
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn one_required_subtype_can_occupy_either_discard_slot() {
    let _scope = fixture_rules::activate(&[(Card::Divination, &DISCARD_PAIR)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let spell = spawn(&mut game, p, Card::Divination, Zone::Hand);
    let other = spawn(&mut game, p, Card::HillGiant, Zone::Hand);
    let wrong = spawn(&mut game, p, Card::Forest, Zone::Hand);
    put(&mut game, p.other(), "Island", Zone::Hand);
    let start = Action::AnnounceCast { card: spell };
    reject(&mut game, start.clone());
    let island = put(&mut game, p, "Island", Zone::Hand);
    let mut short = game.clone();
    short.move_object(other, Zone::Library);
    short.move_object(wrong, Zone::Library);
    reject(&mut short, start.clone());
    let [a, b, c] = [island, other, wrong].map(|id| game.object_ref(id));
    act(&mut game, start);
    open_group(&mut game);
    for (first, second) in [(a, b), (b, a)] {
        let mut branch = game.clone();
        owned(&mut branch, additional_choice(first));
        reject(&mut branch, additional_choice(first));
        if first == b {
            reject(&mut branch, additional_choice(c));
        }
        assert!(branch.observe(p.other()).additional_cost.is_none());
        assert_eq!(branch.object_view(first.card).zone, Zone::Hand);
        owned(&mut branch, additional_choice(second));
        close_group(&mut branch);
        settle(&mut branch);
        for id in [island, other] {
            assert_eq!(branch.object_view(id).zone, Zone::Graveyard);
        }
        assert_eq!(branch.object_view(wrong).zone, Zone::Hand);
        assert_eq!(branch.state.players[p.index()].cards_discarded_this_turn, 2);
        assert_eq!(branch.state.players[p.index()].life, 21);
    }
}
