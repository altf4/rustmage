//! Graveyard casting, alternative-cost selection and atomic card groups.
use crate::support::*;
use crate::thb::{aim, branch};
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const PRINTED: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        escape_cost: Some((
            ManaCost {
                generic: 3,
                colored: [0, 0, 0, 1, 0, 0],
            },
            2,
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const GRANT: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::GrantGraveyardEscape(3)],
    }],
    ..CardRules::EMPTY
};

fn route(game: &Game, card: CardId, granted: Option<u16>) -> Action {
    Action::AnnounceEscape {
        object: game.object_ref(card),
        face: CastFace::Normal,
        granted,
        flash_surcharge: false,
    }
}

fn clause(game: &mut Game, cost: CastCostClause) {
    let view = game.observe(game.actor().unwrap()).cast_costs.unwrap();
    let index = view
        .clauses
        .iter()
        .position(|row| row.clause == cost && !row.paid)
        .unwrap();
    branch(
        game,
        Action::ChooseCastCost {
            clause: index as u16,
        },
    );
}

fn choose_card(game: &mut Game, card: CardId) {
    let object = game.object_ref(card);
    branch(game, Action::ChooseAdditionalCost { object });
}

#[test]
fn printed_escape_exiles_other_cards_simultaneously_and_uses_live_origin_discount() {
    let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, &PRINTED)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let bear = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
        let first = put(&mut g, p, "Forest", Zone::Graveyard);
        let foreign = put(&mut g, p.other(), "Forest", Zone::Graveyard);
        let escape = route(&g, bear, None);
        reject(&mut g, escape.clone());
        let second = put(&mut g, p, "Island", Zone::Graveyard);
        g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 2];
        reject(&mut g, escape.clone());
        put(&mut g, p, "Patrician Geist", Zone::Battlefield);
        let mut off_turn = g.clone();
        off_turn.state.active = p.other();
        reject(&mut off_turn, escape.clone());
        let mut locked = g.clone();
        put(
            &mut locked,
            p.other(),
            "Weathered Runestone",
            Zone::Battlefield,
        );
        reject(&mut locked, escape.clone());
        branch(&mut g, escape.clone());
        assert_eq!(g.object_view(bear).zone, Zone::Stack);
        assert_eq!(
            g.state.announcing.as_ref().unwrap().total_cost,
            Some(ManaCost {
                generic: 2,
                colored: [0, 0, 0, 1, 0, 0]
            })
        );
        branch(&mut g, Action::BeginOrderedCosts);
        clause(&mut g, CastCostClause::Escape(2));
        for invalid in [bear, foreign] {
            let object = g.object_ref(invalid);
            reject(&mut g, Action::ChooseAdditionalCost { object });
        }
        let object = g.object_ref(first);
        choose_card(&mut g, first);
        assert_eq!(g.object_view(first).zone, Zone::Graveyard);
        reject(&mut g, Action::ChooseAdditionalCost { object });
        let view = g.observe(p).additional_cost.unwrap();
        assert_eq!(view.selected_group, [object]);
        assert_eq!(view.candidates, [g.object_ref(second)]);
        assert!(g.observe(p.other()).additional_cost.is_none());
        choose_card(&mut g, second);
        for card in [first, second] {
            assert_eq!(g.object_view(card).zone, Zone::Exile);
        }
        clause(&mut g, CastCostClause::Mana);
        pay(&mut g);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        assert_eq!(
            g.state.stack.last().unwrap().cast.unwrap().method,
            CastMethod::Escape
        );
        settle(&mut g);
        assert_eq!(g.object_view(bear).zone, Zone::Battlefield);
        assert_eq!(g.object_view(foreign).zone, Zone::Graveyard);
        assert!(g.move_object(bear, Zone::Graveyard).moved);
        reject(&mut g, escape);
    }
}

#[test]
fn granted_and_printed_escape_coexist_without_swallowing_normal_permissions() {
    let _scope =
        fixture_rules::activate(&[(Card::GrizzlyBears, &PRINTED), (Card::HillGiant, &GRANT)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let land = put(&mut g, p, "Forest", Zone::Graveyard);
    let foreign = put(&mut g, p.other(), "Grizzly Bears", Zone::Graveyard);
    let second = put(&mut g, p, "Swamp", Zone::Graveyard);
    let third = put(&mut g, p, "Island", Zone::Graveyard);
    g.grant_graveyard_permission(p, g.object_ref(bear), GraveyardCastKind::Cast);
    let intrinsic = route(&g, bear, None);
    let granted = route(&g, bear, Some(3));
    reject(&mut g, granted.clone());
    let grantor = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let duplicate = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    for invalid in [land, foreign] {
        let action = route(&g, invalid, Some(3));
        reject(&mut g, action);
    }
    for action in [&intrinsic, &granted] {
        let wire = serde_json::to_value(action).unwrap();
        assert_eq!(wire["kind"], "AnnounceEscape");
        assert_eq!(serde_json::from_value::<Action>(wire).unwrap(), *action);
    }
    let legal = g.legal_actions();
    assert!(legal.contains(&intrinsic));
    assert!(legal.contains(&Action::AnnounceCast { card: bear }));
    assert_eq!(legal.iter().filter(|a| **a == granted).count(), 1);
    let mut gone = g.clone();
    for id in [grantor, duplicate] {
        assert!(gone.move_object(id, Zone::Exile).moved);
    }
    reject(&mut gone, granted.clone());
    assert!(gone.legal_actions().contains(&intrinsic));
    g.state.players[p.index()].mana = [0, 0, 0, 0, 1, 1];
    reject(&mut g, intrinsic);
    branch(&mut g, granted);
    branch(&mut g, Action::BeginOrderedCosts);
    clause(&mut g, CastCostClause::Mana);
    pay(&mut g);
    clause(&mut g, CastCostClause::Escape(3));
    for id in [land, second, third] {
        choose_card(&mut g, id);
    }
    let spell = g.state.stack.last().unwrap();
    assert_eq!(spell.cast.unwrap().method, CastMethod::GrantedEscape(3));
    assert_eq!(spell.mana_value(), 2);
    settle(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Battlefield);
}

#[test]
fn granted_escape_preserves_discard_and_can_exile_the_just_discarded_card() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &GRANT)]);
    let p = Player::P1;
    let mut g = scenario(p);
    put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, p, "Thrill of Possibility", Zone::Graveyard);
    let first = put(&mut g, p, "Forest", Zone::Graveyard);
    let second = put(&mut g, p, "Swamp", Zone::Graveyard);
    let escape = route(&g, spell, Some(3));
    reject(&mut g, escape.clone());
    let hand = put(&mut g, p, "Island", Zone::Hand);
    branch(&mut g, escape);
    branch(&mut g, Action::BeginOrderedCosts);
    let view = g.observe(p).cast_costs.unwrap();
    let index = view
        .clauses
        .iter()
        .position(|row| row.clause == CastCostClause::Escape(3))
        .unwrap();
    reject(
        &mut g,
        Action::ChooseCastCost {
            clause: index as u16,
        },
    );
    clause(&mut g, CastCostClause::Additional);
    let hidden = g.object_ref(hand);
    assert!(g.observe(p.other()).additional_cost.is_none());
    assert!(g.observe(p.other()).cast_costs.is_none());
    choose_card(&mut g, hand);
    assert_eq!(g.object_view(hand).zone, Zone::Graveyard);
    clause(&mut g, CastCostClause::Escape(3));
    reject(&mut g, Action::ChooseAdditionalCost { object: hidden });
    for id in [hand, first, second] {
        choose_card(&mut g, id);
    }
    clause(&mut g, CastCostClause::Mana);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.hand_count(p), 2);
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
    for id in [hand, first, second] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
}

#[test]
fn granted_escape_binds_x_and_normal_mana_value_with_the_exile_cost() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &GRANT)]);
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, p, "Contortionist Troupe", Zone::Graveyard);
    let first = put(&mut g, p, "Forest", Zone::Graveyard);
    let second = put(&mut g, p, "Forest", Zone::Graveyard);
    let escape = route(&g, spell, Some(3));
    reject(&mut g, escape.clone());
    let third = put(&mut g, p, "Forest", Zone::Graveyard);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 1, 2];
    branch(&mut g, escape);
    reject(&mut g, Action::ChooseX { value: 3 });
    branch(&mut g, Action::ChooseX { value: 2 });
    branch(&mut g, Action::BeginOrderedCosts);
    clause(&mut g, CastCostClause::Escape(3));
    for id in [first, second, third] {
        choose_card(&mut g, id);
    }
    clause(&mut g, CastCostClause::Mana);
    pay(&mut g);
    assert_eq!(g.state.stack.last().unwrap().mana_value(), 3);
    settle(&mut g);
    assert_eq!(stats(&g, spell), (2, 2));
}

const ESCAPES_WITH: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersEscaped,
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::IfEscaped {
                escaped: 12,
                otherwise: 6,
            },
        }],
        ..*PRINTED.extras
    },
    ..CardRules::EMPTY
};

const TITAN: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::SacrificeSourceUnlessEscaped],
    }],
    extras: PRINTED.extras,
    ..CardRules::EMPTY
};

const PREVENT: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CounterProhibition(1)],
    }],
    ..CardRules::EMPTY
};

fn blink(g: &mut Game, p: Player, creature: CardId) {
    let old = g.object_ref(creature);
    let card = put(g, p, "Against All Odds", Zone::Hand);
    act(g, Action::AnnounceCast { card });
    act(g, Action::ChooseMode { mode: 0 });
    aim(g, Target::Card(creature));
    pay(g);
    settle(g);
    assert_ne!(g.object_ref(creature), old);
}

fn escape_bear(g: &mut Game, p: Player, granted: bool) -> CardId {
    let bear = put(g, p, "Grizzly Bears", Zone::Graveyard);
    let count = if granted { 3 } else { 2 };
    let cards: Vec<_> = (0..count)
        .map(|_| put(g, p, "Island", Zone::Graveyard))
        .collect();
    let action = route(g, bear, granted.then_some(count));
    branch(g, action);
    branch(g, Action::BeginOrderedCosts);
    clause(g, CastCostClause::Mana);
    pay(g);
    clause(g, CastCostClause::Escape(count));
    for id in cards {
        choose_card(g, id);
    }
    assert!(g.object_view(bear).escaped);
    bear
}

#[test]
fn an_escape_receipt_survives_only_the_spell_to_permanent_transition() {
    let _scope = fixture_rules::activate(&[
        (Card::GrizzlyBears, &ESCAPES_WITH),
        (Card::HillGiant, &GRANT),
    ]);
    let p = Player::P0;
    for granted in [false, true] {
        let mut g = scenario(p);
        put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let bear = escape_bear(&mut g, p, granted);
        let spell = g.state.stack.last().unwrap().clone();
        let mut counter = g.clone();
        assert!(counter.counter_stack_item(spell.id, false));
        assert_eq!(counter.object_view(bear).zone, Zone::Graveyard);
        assert!(!counter.object_view(bear).escaped);
        let copy = g.allocate_spell_copy(&spell, p);
        let token = copy.source.unwrap().id;
        g.state.stack.push(copy);
        settle(&mut g);
        assert!(g.object_view(bear).escaped);
        assert!(!g.object_view(token).escaped);
        assert_eq!(g.counter_count(bear, CounterKind::PlusOne), 12);
        assert_eq!(g.counter_count(token, CounterKind::PlusOne), 6);
        assert_eq!(g.hand_count(p), 1);
        blink(&mut g, p, bear);
        assert!(!g.object_view(bear).escaped);
        assert_eq!(g.counter_count(bear, CounterKind::PlusOne), 6);
        assert_eq!(g.hand_count(p), 1);
    }
}

#[test]
fn escape_entry_counters_use_one_replaced_amount_and_trigger_independently() {
    let _scope = fixture_rules::activate(&[
        (Card::GrizzlyBears, &ESCAPES_WITH),
        (Card::HillGiant, &PREVENT),
    ]);
    let p = Player::P0;
    for (provider, expected) in [("Doubling Season", 24), ("Hill Giant", 0)] {
        let mut g = scenario(p);
        put(&mut g, p, provider, Zone::Battlefield);
        let bear = escape_bear(&mut g, p, false);
        settle(&mut g);
        assert!(g.object_view(bear).escaped);
        assert_eq!(g.counter_count(bear, CounterKind::PlusOne), expected);
        assert_eq!(g.hand_count(p), 1);
    }
}

#[test]
fn sacrifice_unless_escaped_is_a_real_trigger_even_after_escape() {
    let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, &TITAN)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let ordinary = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    g.grant_graveyard_permission(p, g.object_ref(ordinary), GraveyardCastKind::Cast);
    cast(&mut g, ordinary, None);
    settle(&mut g);
    assert_eq!(g.object_view(ordinary).zone, Zone::Graveyard);
    let escaped = escape_bear(&mut g, p, false);
    branch(&mut g, Action::Pass);
    branch(&mut g, Action::Pass);
    assert_eq!(g.object_view(escaped).zone, Zone::Battlefield);
    assert_eq!(g.state.stack.len(), 1);
    assert!(matches!(
        g.state.stack[0].kind,
        StackKind::TriggeredAbility { .. }
    ));
    settle(&mut g);
    assert_eq!(g.object_view(escaped).zone, Zone::Battlefield);
    blink(&mut g, p, escaped);
    assert_eq!(g.object_view(escaped).zone, Zone::Graveyard);
}
