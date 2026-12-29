//! Graveyard casting, alternative-cost selection and atomic card groups.
use crate::support::*;
use crate::thb::{
    aim, branch, choose_clause as clause, escape_action as route, pay_card as choose_card,
    pay_escape,
};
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

const DOUBLE_RED: CardRules = CardRules {
    extras: &CardExtras {
        escape_cost: Some((
            ManaCost {
                generic: 0,
                colored: [0, 0, 0, 2, 0, 0],
            },
            8,
        )),
        ..CardExtras::EMPTY
    },
    ..PRINTED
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
        program: &[Instruction::draw(1)],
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

fn granted_game(p: Player, name: &str) -> (Game, CardId, [CardId; 3]) {
    let mut g = scenario(p);
    put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, p, name, Zone::Graveyard);
    let fuel = [(); 3].map(|_| put(&mut g, p, "Forest", Zone::Graveyard));
    (g, spell, fuel)
}

#[test]
fn granted_escape_casts_one_face_for_its_own_cost_and_resolves_adventure_normally() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &GRANT)]);
    let p = Player::P0;
    let (mut g, spell, fuel) = granted_game(p, "Imodane's Recruiter");
    g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 4];
    let normal = route(&g, spell, Some(3));
    reject(&mut g, normal);
    let adventure = Action::AnnounceEscape {
        object: g.object_ref(spell),
        face: CastFace::Adventure,
        granted: Some(3),
        flash_surcharge: false,
    };
    branch(&mut g, adventure);
    pay_escape(&mut g, &fuel);
    let face = g.spell_characteristics().pop().unwrap();
    assert_eq!((face.name, face.mana_value), ("Train Troops", 5));
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    settle(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Exile);
    assert_eq!(g.controlled_token_ids(p).count(), 2);
    g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 2];
    branch(&mut g, Action::AnnounceExile { card: spell });
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Battlefield);
    assert!(!g.object_view(spell).escaped);

    let (mut split, card, fuel) = granted_game(p, "Flotsam // Jetsam");
    let object = split.object_ref(card);
    let action = |face| Action::AnnounceEscape {
        object,
        face,
        granted: Some(3),
        flash_surcharge: false,
    };
    split.state.players[p.index()].mana = [0, 1, 0, 0, 0, 1];
    reject(&mut split, action(CastFace::Normal));
    reject(&mut split, action(CastFace::SplitRight));
    branch(&mut split, action(CastFace::SplitLeft));
    choose(&mut split, |action| {
        matches!(action, Action::ChooseSpellCost { .. })
    });
    pay_escape(&mut split, &fuel);
    let face = split.spell_characteristics().pop().unwrap();
    assert_eq!((face.name, face.mana_value), ("Flotsam", 2));
    settle(&mut split);
    assert_eq!(split.object_view(card).zone, Zone::Graveyard);
    assert_eq!(split.controlled_token_ids(p).count(), 1);
}

#[test]
fn zero_and_phyrexian_costs_are_still_payable_through_granted_escape() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &GRANT)]);
    let p = Player::P1;
    let (mut g, spell, fuel) = granted_game(p, "Tormod's Crypt");
    g.state.players[p.index()].mana = [0; 6];
    let escape = route(&g, spell, Some(3));
    branch(&mut g, escape);
    pay_escape(&mut g, &fuel);
    settle(&mut g);
    assert!(g.object_view(spell).escaped);
    assert_eq!(g.object_view(spell).zone, Zone::Battlefield);

    let (mut g, spell, fuel) = granted_game(p, "Jace, the Perfected Mind");
    g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 2];
    let escape = route(&g, spell, Some(3));
    branch(&mut g, escape);
    let cost = g
        .observe(p)
        .cost_choices
        .iter()
        .find(|option| option.phyrexian_life == Some(2))
        .unwrap()
        .index;
    branch(&mut g, Action::ChooseSpellCost { cost });
    branch(&mut g, Action::BeginOrderedCosts);
    clause(&mut g, CastCostClause::Life(2));
    clause(&mut g, CastCostClause::Escape(3));
    for id in fuel {
        choose_card(&mut g, id);
    }
    clause(&mut g, CastCostClause::Mana);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 18);
    assert_eq!(g.counter_count(spell, CounterKind::Loyalty), 3);
}

#[test]
fn granted_escape_and_delve_cannot_reuse_the_same_graveyard_cards() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &GRANT)]);
    let p = Player::P0;
    let (mut g, spell, fuel) = granted_game(p, "Quick Study");
    put(&mut g, p, "Teval, Arbiter of Virtue", Zone::Battlefield);
    g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
    let first = put(&mut g, p, "Island", Zone::Graveyard);
    let escape = route(&g, spell, Some(3));
    reject(&mut g, escape.clone());
    let second = put(&mut g, p, "Island", Zone::Graveyard);
    branch(&mut g, escape);
    branch(&mut g, Action::BeginDelve);
    clause(&mut g, CastCostClause::Mana);
    let delvers = [first, second].map(|id| g.object_ref(id));
    for object in delvers {
        branch(&mut g, Action::ChooseDelver { object });
    }
    pay(&mut g);
    clause(&mut g, CastCostClause::Escape(3));
    for object in delvers {
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    for id in fuel {
        choose_card(&mut g, id);
    }
    settle(&mut g);
    assert_eq!(g.hand_count(p), 2);
    assert_eq!(g.state.players[p.index()].life, 17);
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
}

const GRAVE_TARGET: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::graveyard(
            0,
            TargetRelation::Any,
        ))),
        &[Instruction::EXILE, Instruction::draw(1)],
    ),
    ..CardRules::EMPTY
};

#[test]
fn the_graveyard_target_may_pay_escape_but_then_becomes_illegal() {
    let _scope =
        fixture_rules::activate(&[(Card::HillGiant, &GRANT), (Card::Shock, &GRAVE_TARGET)]);
    let p = Player::P1;
    let (mut g, spell, fuel) = granted_game(p, "Shock");
    let opposing = put(&mut g, p.other(), "Forest", Zone::Graveyard);
    let escape = route(&g, spell, Some(3));
    branch(&mut g, escape);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(spell),
        },
    );
    for target in [fuel[0], opposing] {
        let mut child = g.clone();
        aim(&mut child, Target::Card(target));
        pay_escape(&mut child, &fuel);
        settle(&mut child);
        assert_eq!(child.object_view(spell).zone, Zone::Graveyard);
        assert_eq!(child.hand_count(p), usize::from(target == opposing));
        assert_eq!(child.object_view(target).zone, Zone::Exile);
    }
}

#[test]
fn granted_escape_never_combines_with_a_discounted_alternative() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &GRANT)]);
    let p = Player::P0;
    let (mut g, spell, fuel) = granted_game(p, "Blasphemous Edict");
    // Both players' creatures count for an ordinary cast. Even once this
    // cost is available, it cannot replace the mana part of escape.
    for _ in 0..11 {
        put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    }
    g.state.players[p.index()].mana = [0, 0, 1, 0, 0, 0];
    let mut ordinary = g.clone();
    ordinary.move_object(spell, Zone::Hand);
    let discounted = Action::AnnounceCast { card: spell };
    reject(&mut ordinary, discounted.clone());
    put(&mut ordinary, p.other(), "Grizzly Bears", Zone::Battlefield);
    branch(&mut ordinary, discounted);
    choose(&mut ordinary, |action| {
        matches!(action, Action::ChooseSpellCost { .. })
    });
    pay(&mut ordinary);
    assert_eq!(ordinary.state.players[p.index()].mana, [0; 6]);
    assert_eq!(ordinary.state.stack.last().unwrap().mana_value(), 5);

    put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let escape = route(&g, spell, Some(3));
    reject(&mut g, escape.clone());
    g.state.players[p.index()].mana = [0, 0, 2, 0, 0, 3];
    branch(&mut g, escape);
    pay_escape(&mut g, &fuel);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert_eq!(g.state.stack.last().unwrap().mana_value(), 5);
}

#[test]
fn escape_cost_search_bounds_inert_groups_before_and_during_payment() {
    use rustmage_core::engine::funding::cast_cost_planning::TEST_GRAVEYARD_GROUP_PROJECTIONS as GROUPS;
    let _scope =
        fixture_rules::activate(&[(Card::GrizzlyBears, &DOUBLE_RED), (Card::HillGiant, &GRANT)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let cards: Vec<_> = (0..10)
        .map(|_| put(&mut g, p, "Forest", Zone::Graveyard))
        .collect();
    put(&mut g, p.other(), "Angel of Vitality", Zone::Battlefield);
    let escape = route(&g, spell, None);
    g.state.players[p.index()].mana = [0; 6];
    // Count work directly. Even ten cards would previously project 45 groups.
    let no_groups = |game: &Game| {
        GROUPS.set(0);
        let actions = game.legal_actions();
        assert!(
            !actions
                .iter()
                .any(|a| matches!(a, Action::AnnounceEscape { .. }))
        );
        assert_eq!(GROUPS.get(), 0);
    };
    no_groups(&g);
    let mut granted = g.clone();
    put(&mut granted, p, "Hill Giant", Zone::Battlefield);
    for _ in 0..4 {
        put(&mut granted, p, "Grizzly Bears", Zone::Graveyard);
    }
    no_groups(&granted);
    // Even enough mana of the wrong color cannot pay RR.
    g.state.players[p.index()].mana = [0, 0, 0, 0, 2, 0];
    no_groups(&g);
    g.state.players[p.index()].mana = [0, 0, 0, 2, 0, 0];
    branch(&mut g, escape);
    branch(&mut g, Action::BeginOrderedCosts);
    clause(&mut g, CastCostClause::Escape(8));
    for i in 0..8 {
        GROUPS.set(0);
        let listed: Vec<_> = g
            .legal_actions()
            .into_iter()
            .filter_map(|action| match action {
                Action::ChooseAdditionalCost { object } => Some(object.card),
                _ => None,
            })
            .collect();
        assert_eq!(listed, cards[i..]);
        assert!(GROUPS.get() <= 1, "projected {} groups", GROUPS.get());
        choose_card(&mut g, cards[i]);
    }
    clause(&mut g, CastCostClause::Mana);
    pay(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    for (i, &id) in cards.iter().enumerate() {
        assert_eq!(
            g.object_view(id).zone,
            if i < 8 { Zone::Exile } else { Zone::Graveyard }
        );
    }
}

#[test]
fn granted_escape_bounds_mana_with_a_printed_discard_and_preserves_land_funding() {
    use rustmage_core::engine::funding::cast_cost_planning::TEST_GRAVEYARD_GROUP_PROJECTIONS as GROUPS;
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &GRANT)]);
    let p = Player::P1;
    let mut g = scenario(p);
    g.state.players[p.index()].mana = [0; 6];
    put(&mut g, p, "Hill Giant", Zone::Battlefield);
    put(&mut g, p, "Angel of Vitality", Zone::Battlefield);
    let spell = put(&mut g, p, "Thrill of Possibility", Zone::Graveyard);
    put(&mut g, p, "Swamp", Zone::Hand);
    for _ in 0..6 {
        put(&mut g, p, "Forest", Zone::Graveyard);
    }
    let escape = route(&g, spell, Some(3));
    GROUPS.set(0);
    assert!(!g.legal_actions().contains(&escape));
    assert_eq!(GROUPS.get(), 0);
    // Mana abilities are still reachable outside a given locked payment node.
    put(&mut g, p, "Mountain", Zone::Battlefield);
    assert!(!g.legal_actions().contains(&escape));
    put(&mut g, p, "Mountain", Zone::Battlefield);
    assert!(g.legal_actions().contains(&escape));
}

#[test]
fn escape_planning_distinguishes_live_helpers_and_restricted_mana() {
    use rustmage_core::engine::funding::cast_cost_planning::TEST_GRAVEYARD_GROUP_PROJECTIONS as GROUPS;
    let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, &PRINTED)]);
    let p = Player::P0;
    let mut base = scenario(p);
    base.state.players[p.index()].mana = [0; 6];
    let spell = put(&mut base, p, "Grizzly Bears", Zone::Graveyard);
    for _ in 0..4 {
        put(&mut base, p, "Forest", Zone::Graveyard);
    }
    let escape = route(&base, spell, None);
    let no_groups = |g: &Game| {
        GROUPS.set(0);
        assert!(!g.legal_actions().contains(&escape));
        assert_eq!(GROUPS.get(), 0);
    };
    let mut opposing = base.clone();
    put(
        &mut opposing,
        p.other(),
        "Eirdu, Carrier of Dawn",
        Zone::Battlefield,
    );
    no_groups(&opposing);
    let mut own = base.clone();
    put(&mut own, p, "Eirdu, Carrier of Dawn", Zone::Battlefield);
    own.state.players[p.index()].mana = [0, 0, 0, 1, 0, 2];
    assert!(own.legal_actions().contains(&escape));
    let mut delve = base.clone();
    put(&mut delve, p, "Teval, Arbiter of Virtue", Zone::Battlefield);
    delve.state.players[p.index()].mana = [0, 0, 0, 1, 0, 0];
    no_groups(&delve);
    put(&mut delve, p, "Island", Zone::Graveyard);
    assert!(delve.legal_actions().contains(&escape));
    for restriction in [
        ManaRestrictionView::InstantSorcery,
        ManaRestrictionView::CastFromOwnGraveyard,
    ] {
        let mut g = base.clone();
        let mana = [0, 0, 0, 1, 0, 3];
        g.state.players[p.index()].mana = mana;
        g.add_produced_mana_lot(
            p,
            mana,
            mana_lots::Quality {
                restriction,
                ..mana_lots::Quality::ORDINARY
            },
        );
        if restriction == ManaRestrictionView::InstantSorcery {
            no_groups(&g);
        } else {
            assert!(g.legal_actions().contains(&escape));
        }
    }
}

#[test]
fn escape_spending_permissions_require_a_controlled_provider() {
    use rustmage_core::engine::funding::cast_cost_planning::TEST_GRAVEYARD_GROUP_PROJECTIONS as GROUPS;
    let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, &DOUBLE_RED)]);
    let p = Player::P1;
    for controller in [p.other(), p] {
        let mut g = scenario(p);
        let spell = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
        for _ in 0..10 {
            put(&mut g, p, "Forest", Zone::Graveyard);
        }
        let orrery = put(&mut g, controller, "Chromatic Orrery", Zone::Battlefield);
        g.state.objects[orrery as usize].tapped = true;
        g.state.players[p.index()].mana = [0, 0, 0, 0, 2, 0];
        let escape = route(&g, spell, None);
        GROUPS.set(0);
        assert_eq!(g.legal_actions().contains(&escape), controller == p);
        assert_eq!(GROUPS.get(), 0);
    }
}

#[test]
fn escape_bounds_contributors_even_with_ability_removal() {
    use rustmage_core::engine::funding::cast_cost_planning::TEST_GRAVEYARD_GROUP_PROJECTIONS as GROUPS;
    let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, &DOUBLE_RED)]);
    let p = Player::P0;
    let mut g = scenario(p);
    g.state.players[p.index()].mana = [0; 6];
    let spell = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    for _ in 0..10 {
        put(&mut g, p, "Forest", Zone::Graveyard);
    }
    let escape = route(&g, spell, None);
    let no_groups = |game: &Game| {
        GROUPS.set(0);
        assert!(!game.legal_actions().contains(&escape));
        assert_eq!(GROUPS.get(), 0);
    };
    let god = put(
        &mut g,
        p.other(),
        "Eirdu, Carrier of Dawn",
        Zone::Battlefield,
    );
    let aura = put(&mut g, p.other(), "Witness Protection", Zone::Battlefield);
    g.state.objects[aura as usize].attached_to = Some(g.object_ref(god));
    no_groups(&g);
    // Even a potential grant to the caster has only one untapped helper.
    let mut own = g.clone();
    put(&mut own, p, "Eirdu, Carrier of Dawn", Zone::Battlefield);
    no_groups(&own);
    // An opposing spending permission and opposing convoke provider cannot
    // use the caster's creatures or change how the caster spends green.
    put(&mut g, p.other(), "Chromatic Orrery", Zone::Battlefield);
    for _ in 0..2 {
        put(&mut g, p, "Hill Giant", Zone::Battlefield);
    }
    g.state.players[p.index()].mana = [0, 0, 0, 0, 2, 0];
    no_groups(&g);
    put(&mut g, p, "Eirdu, Carrier of Dawn", Zone::Battlefield);
    assert!(g.legal_actions().contains(&escape));
}

#[test]
fn escape_keeps_fixed_convoke_colors_and_attached_ability_removal() {
    use rustmage_core::engine::funding::cast_cost_planning::TEST_GRAVEYARD_GROUP_PROJECTIONS as GROUPS;
    let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, &DOUBLE_RED)]);
    let p = Player::P1;
    let mut g = scenario(p);
    g.state.players[p.index()].mana = [0; 6];
    let spell = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    for _ in 0..10 {
        put(&mut g, p, "Forest", Zone::Graveyard);
    }
    let escape = route(&g, spell, None);
    let check = |game: &Game, legal| {
        GROUPS.set(0);
        assert_eq!(game.legal_actions().contains(&escape), legal);
        assert_eq!(GROUPS.get(), 0);
    };
    let god = put(&mut g, p, "Eirdu, Carrier of Dawn", Zone::Battlefield);
    put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let opponent = put(&mut g, p.other(), "Angel of Vitality", Zone::Battlefield);
    let mut unrelated = g.clone();
    let aura = put(
        &mut unrelated,
        p.other(),
        "Witness Protection",
        Zone::Battlefield,
    );
    unrelated.state.objects[aura as usize].attached_to = Some(unrelated.object_ref(opponent));
    // Having two untapped creatures is insufficient to convoke two red symbols.
    check(&unrelated, false);
    for _ in 0..2 {
        put(&mut unrelated, p, "Hill Giant", Zone::Battlefield);
        put(&mut g, p, "Hill Giant", Zone::Battlefield);
    }
    check(&unrelated, true);
    let aura = put(&mut g, p.other(), "Witness Protection", Zone::Battlefield);
    g.state.objects[aura as usize].attached_to = Some(g.object_ref(god));
    check(&g, false);
}

#[test]
fn escape_matches_controller_specific_color_and_type_layers_without_group_search() {
    use rustmage_core::engine::funding::cast_cost_planning::TEST_GRAVEYARD_GROUP_PROJECTIONS as GROUPS;
    let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, &DOUBLE_RED)]);
    let p = Player::P0;
    let mut base = scenario(p);
    base.state.players[p.index()].mana = [0; 6];
    let spell = put(&mut base, p, "Grizzly Bears", Zone::Graveyard);
    for _ in 0..10 {
        put(&mut base, p, "Forest", Zone::Graveyard);
    }
    let escape = route(&base, spell, None);
    let check = |game: &Game, legal| {
        GROUPS.set(0);
        assert_eq!(game.legal_actions().contains(&escape), legal);
        assert_eq!(GROUPS.get(), 0);
    };
    for controller in [p.other(), p] {
        let mut colored = base.clone();
        put(&mut colored, p, "Eirdu, Carrier of Dawn", Zone::Battlefield);
        put(&mut colored, p, "Bear Cub", Zone::Battlefield);
        put(
            &mut colored,
            controller,
            "Leyline of the Guildpact",
            Zone::Battlefield,
        );
        check(&colored, controller == p);
        put(
            &mut colored,
            p.other(),
            "Ygra, Eater of All",
            Zone::Battlefield,
        );
        check(&colored, controller == p);
        let mut tagged = base.clone();
        put(
            &mut tagged,
            controller,
            "Encroaching Mycosynth",
            Zone::Battlefield,
        );
        let mana = [0, 0, 0, 2, 0, 0];
        tagged.state.players[p.index()].mana = mana;
        tagged.add_produced_mana_lot(
            p,
            mana,
            mana_lots::Quality {
                restriction: ManaRestrictionView::ArtifactSpell,
                ..mana_lots::Quality::ORDINARY
            },
        );
        check(&tagged, controller == p);
    }
}

#[test]
fn escape_keeps_exact_prefixes_when_graveyard_types_protect_a_spending_permission() {
    const PROVIDER: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        static_groups: &[
            StaticAbilityGroup {
                line: 0,
                first_layer: AbilityLayer::Type,
                fragments: &[StaticAbilityFragment::SourceGraveyardAllTypes {
                    kind: 1,
                    minimum: 2,
                }],
            },
            StaticAbilityGroup {
                line: 1,
                first_layer: AbilityLayer::Rule,
                fragments: &[StaticAbilityFragment::SpendManaAsAnyColor],
            },
        ],
        ..CardRules::EMPTY
    };
    let _scope =
        fixture_rules::activate(&[(Card::GrizzlyBears, &PRINTED), (Card::HillGiant, &PROVIDER)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let provider = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let creatures = [(); 2].map(|_| put(&mut g, p, "Bear Cub", Zone::Graveyard));
    let lands = [(); 2].map(|_| put(&mut g, p, "Forest", Zone::Graveyard));
    put(&mut g, p.other(), "Sludge Monster", Zone::Battlefield);
    g.add_counter(provider, CounterKind::Slime, 1);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 4, 0];
    let escape = route(&g, spell, None);
    branch(&mut g, escape);
    branch(&mut g, Action::BeginOrderedCosts);
    let mut mana_first = g.clone();
    clause(&mut mana_first, CastCostClause::Mana);
    pay(&mut mana_first);
    clause(&mut mana_first, CastCostClause::Escape(2));
    for id in creatures {
        choose_card(&mut mana_first, id);
    }
    // Losing either creature first makes the provider a non-Horror. The
    // slime counter then removes the permission to spend green for red.
    clause(&mut g, CastCostClause::Escape(2));
    assert_eq!(
        g.observe(p).additional_cost.unwrap().candidates,
        lands.map(|id| g.object_ref(id))
    );
    for id in lands {
        choose_card(&mut g, id);
    }
    clause(&mut g, CastCostClause::Mana);
    pay(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
}

#[test]
fn granted_escape_counts_as_an_ability_even_when_it_cannot_be_used() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &GRANT)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let vanilla = put(&mut g, p, "Swab Goblin", Zone::Graveyard);
        let other = put(&mut g, p.other(), "Swab Goblin", Zone::Graveyard);
        let card = put(&mut g, p, "Rise from the Wreck", Zone::Hand);
        let target = Action::ChooseTarget {
            target: Target::Card(vanilla),
        };
        let last_group = |g: &mut Game| {
            act(g, Action::AnnounceCast { card });
            // Skip creature. The engine skips the empty Mount and Vehicle
            // groups. Only a creature with no abilities can be chosen now.
            act(g, Action::FinishTargets);
        };
        assert!(!g.object_has_rules_abilities(vanilla));
        let mut response = g.clone();
        last_group(&mut response);
        branch(&mut response, target.clone());
        pay(&mut response);
        let provider = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let escape = route(&g, vanilla, Some(3));
        reject(&mut g, escape);
        assert!(!g.object_has_rules_abilities(other));
        let mut locked = g.clone();
        put(
            &mut locked,
            p.other(),
            "Weathered Runestone",
            Zone::Battlefield,
        );
        last_group(&mut locked);
        reject(&mut locked, target.clone());
        assert!(g.object_has_rules_abilities(vanilla));
        put(&mut response, p, "Hill Giant", Zone::Battlefield);
        settle(&mut response);
        assert_eq!(response.object_view(vanilla).zone, Zone::Graveyard);
        g.move_object(provider, Zone::Exile);
        last_group(&mut g);
        branch(&mut g, target);
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.object_view(vanilla).zone, Zone::Hand);
    }
}

#[test]
fn escape_shortfall_skips_inert_taps_but_accepts_a_mana_sacrifice_as_the_last_card() {
    use rustmage_core::engine::funding::FundingState;
    let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, &PRINTED)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let fuel = put(&mut g, p, "Island", Zone::Graveyard);
    put(&mut g, p.other(), "Island", Zone::Graveyard);
    let escape = route(&g, spell, None);
    g.state.players[p.index()].mana = [0; 6];
    for (source, with_demigod) in [
        ("Nyx Lotus", false),
        ("Altar of the Pantheon", false),
        ("Altar of the Pantheon", true),
    ] {
        let mut lands = g.clone();
        for _ in 0..7 {
            put(&mut lands, p, "Mountain", Zone::Battlefield);
        }
        put(&mut lands, p, source, Zone::Battlefield);
        if with_demigod {
            put(
                &mut lands,
                p,
                "Anax, Hardened in the Forge",
                Zone::Battlefield,
            );
        }
        let mut public_actions = None;
        for hidden in ["Forest", "Ashiok, Wicked Manipulator"] {
            let mut lands = lands.clone();
            let secret = put(&mut lands, p.other(), hidden, Zone::Hand);
            let view = lands.observe(p);
            assert!(view.objects.iter().all(|o| o.id != secret));
            assert!(!view.actions.contains(&escape));
            if let Some(previous) = public_actions.replace(view.actions) {
                assert_eq!(lands.legal_actions(), previous);
            }
            reject(&mut lands, escape.clone());
            let extra = put(&mut lands, p, "Swamp", Zone::Graveyard);
            act(&mut lands, escape.clone());
            // Examine the same funding problem one card short, after locking its cost.
            // Count the explored mana states instead of setting a time limit.
            lands.move_object(extra, Zone::Exile);
            let goal = lands.funding_goal(lands.state.announcing.as_ref().unwrap());
            let world = FundingState::from_game(&lands, &goal);
            rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.set(0);
            assert!(!world.reachable(&goal));
            assert!(
                rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.get() == 0,
                "{source}, demigod {with_demigod}, hidden {hidden}, explored {} tap states",
                rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.get()
            );
        }
    }

    let hound = put(&mut g, p, "Goldhound", Zone::Battlefield);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 3];
    branch(&mut g, escape);
    branch(
        &mut g,
        Action::ActivateMana {
            card: hound,
            ability: 0,
            production: [0, 0, 0, 1, 0, 0],
            payment: [0; 6],
            counter_payment: Counters::default(),
        },
    );
    assert_eq!(g.object_view(hound).zone, Zone::Graveyard);
    pay_escape(&mut g, &[fuel, hound]);
    settle(&mut g);
    assert!(g.object_view(spell).escaped && g.on_battlefield(spell));
    assert_eq!(g.object_view(hound).zone, Zone::Exile);
}

#[test]
fn escape_preserves_a_portal_life_payment_replaced_by_ashiok() {
    use rustmage_core::engine::funding::FundingState;
    let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, &PRINTED)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let ashiok = put(&mut g, p, "Ashiok, Wicked Manipulator", Zone::Battlefield);
    g.add_counter(ashiok, CounterKind::Loyalty, 5);
    let portal = put(&mut g, p, "Thran Portal", Zone::Hand);
    act(&mut g, Action::PlayLand { card: portal });
    act(
        &mut g,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::BasicLandType(BasicLandType::Mountain),
        },
    );
    let spell = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let one = put(&mut g, p, "Island", Zone::Graveyard);
    let top = put(&mut g, p, "Opt", Zone::Library);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 3];
    let escape = route(&g, spell, None);
    reject(&mut g, escape.clone());
    let two = put(&mut g, p, "Swamp", Zone::Graveyard);
    reject(&mut g, escape.clone());

    // Resolve Ashiok's library exile before pricing the escape cost.

    choose(
        &mut g,
        |a| matches!(a, Action::AnnounceMana { card, production, .. } if *card == portal && *production == [0,0,0,1,0,0]),
    );
    pay(&mut g);
    assert!(g.object_view(portal).tapped);
    assert_eq!(g.state.players[p.index()].life, 20);
    assert_eq!(g.object_view(top).zone, Zone::Exile);
    branch(&mut g, escape);
    let mut short = g.clone();
    short.move_object(two, Zone::Exile);
    let goal = short.funding_goal(short.state.announcing.as_ref().unwrap());
    rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.set(0);
    assert!(!FundingState::from_game(&short, &goal).reachable(&goal));
    assert!(rustmage_core::engine::funding::planner::TEST_PAYMENT_PROJECTIONS.get() <= 1);
    pay_escape(&mut g, &[one, two]);
    settle(&mut g);
    assert!(g.object_view(spell).escaped && g.on_battlefield(spell));
}
