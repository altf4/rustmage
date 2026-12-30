use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const PIT: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility {
        exhaust: false,
        cycling: false,
        once_per_turn: false,
        sorcery: false,
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::StatAtLeast {
            value: StatValue::OpponentLostLifeThisTurn,
            minimum: 1,
        },
        cost: ActivationCost {
            colored: [0, 0, 0, 1, 0, 0],
            generic: 1,
            mana_component: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::SacrificeAndDiscardCard,
                filter: SacrificeFilter {
                    subtype: Some("Vampire"),
                    ..SacrificeFilter::ANY
                },
            }),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(2)],
    }],
    ..CardRules::EMPTY
};
fn activate(id: CardId) -> Action {
    Action::AnnounceActivate {
        card: id,
        ability: 0,
        counter_payment: Counters::default(),
    }
}
fn pay_clause(g: &mut Game, clause: CastCostClause, id: Option<CardId>) {
    if g.legal_actions().contains(&Action::BeginOrderedCosts) {
        act(g, Action::BeginOrderedCosts);
    }
    let idx = g
        .state
        .announcing
        .as_ref()
        .unwrap()
        .cast_costs
        .as_ref()
        .unwrap()
        .clauses
        .iter()
        .position(|row| !row.paid && row.clause == clause)
        .unwrap();
    act(g, Action::ChooseCastCost { clause: idx as u16 });
    if let Some(id) = id {
        let object = g.object_ref(id);
        act(g, Action::ChooseAdditionalCost { object });
    } else {
        pay(g);
    }
}
#[test]
fn ordered_discard_and_sacrifice_require_both_resources_and_can_be_paid_in_either_order() {
    let def = Card::from_name("Vampire Nighthawk").unwrap();
    let _r = fixture_rules::activate(&[(def, &PIT), (Card::GrizzlyBears, &PIT)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let vampire = put(&mut g, p, "Vampire Nighthawk", Zone::Battlefield);
    let hand = put(&mut g, p, "Island", Zone::Hand);
    reject(&mut g, activate(vampire));
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, spell, Some(Target::Player(p.other())));
    settle(&mut g);
    let mut empty = g.clone();
    empty.move_object(hand, Zone::Exile);
    reject(&mut empty, activate(vampire));
    let mut no_vampire = g.clone();
    no_vampire.move_object(vampire, Zone::Hand);
    let bear = put(&mut no_vampire, p, "Grizzly Bears", Zone::Battlefield);
    reject(&mut no_vampire, activate(bear));
    let mut no_mana = g.clone();
    no_mana.state.players[p.index()].mana = [0; 6];
    reject(&mut no_mana, activate(vampire));
    let kindred = put(&mut g, p, "Firdoch Core", Zone::Battlefield);
    assert!(!g.object_view(kindred).is_creature());
    assert!(!g.state.objects[vampire as usize].tapped);
    g.gain_life(p.other(), 2);
    assert_eq!(g.state.players[p.other().index()].life, 20);
    let action = activate(vampire);
    let index = g.legal_actions().iter().position(|a| *a == action).unwrap();
    let mut indexed = g.clone();
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    act(&mut g, action);
    assert_eq!(g.snapshot(), indexed.snapshot());
    let payment = g.snapshot();
    for (sacrifice, eligible) in [
        (CastCostClause::Additional, vampire),
        (CastCostClause::OriginDiscard(None), kindred),
    ] {
        g.restore(&payment).unwrap();
        let discard = CastCostClause::OriginDiscard(None);
        let other = if sacrifice == discard {
            CastCostClause::Additional
        } else {
            discard
        };
        for clause in [sacrifice, other] {
            pay_clause(
                &mut g,
                clause,
                Some(if clause == discard { hand } else { eligible }),
            );
        }
        pay_clause(&mut g, CastCostClause::Mana, None);
        assert_eq!(g.object_view(hand).zone, Zone::Graveyard);
        assert_eq!(g.object_view(eligible).zone, Zone::Graveyard);
        let before = g.state.players[p.index()].cards_drawn_this_turn;
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, before + 2);
    }
}

const GRANDEUR: CardRules = CardRules {
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::SacrificePermanentsAndDiscardNamed {
                    count: 2,
                    name: "Grizzly Bears",
                },
                filter: SacrificeFilter {
                    kinds: 2,
                    subtype: Some("Mountain"),
                    ..PIT.activated[0].cost.additional.unwrap().filter
                },
            }),
            ..ActivationCost::ZERO
        },
        ..PIT.activated[0]
    }],
    ..PIT
};

#[test]
fn named_discard_and_group_sacrifice_require_distinct_matching_objects_in_either_order() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &GRANDEUR)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let land = put(&mut g, p, "Mountain", Zone::Battlefield);
    let opposing = put(&mut g, p.other(), "Mountain", Zone::Battlefield);
    let other = put(&mut g, p, "Swamp", Zone::Battlefield);
    let wrong = put(&mut g, p, "Island", Zone::Hand);
    let named = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    reject(&mut g, activate(source));
    let land2 = put(&mut g, p, "Mountain", Zone::Battlefield);
    let mut missing = g.clone();
    missing.move_object(named, Zone::Exile);
    reject(&mut missing, activate(source));
    let idx = g
        .legal_actions()
        .iter()
        .position(|a| *a == activate(source))
        .unwrap();
    let mut indexed = g.clone();
    indexed.apply_index(p, indexed.revision(), idx).unwrap();
    act(&mut g, activate(source));
    assert_eq!(g.snapshot(), indexed.snapshot());
    let choose = |id| Action::ChooseAdditionalCost {
        object: g.object_ref(id),
    };
    let [first, second, wrong_land, wrong_owner, wrong_name] =
        [land, land2, other, opposing, wrong].map(choose);
    let discard = CastCostClause::OriginDiscardNamed {
        name: "Grizzly Bears",
        selected: None,
    };
    let checkpoint = g.snapshot();
    for discard_first in [false, true] {
        g.restore(&checkpoint).unwrap();
        if discard_first {
            pay_clause(&mut g, discard, Some(named));
        }
        pay_clause(&mut g, CastCostClause::Additional, Some(land));
        assert_eq!(g.object_view(land).zone, Zone::Battlefield);
        reject(&mut g, first.clone());
        reject(&mut g, wrong_owner.clone());
        reject(&mut g, wrong_land.clone());
        act(&mut g, second.clone());
        if !discard_first {
            let idx = g
                .state
                .announcing
                .as_ref()
                .unwrap()
                .cast_costs
                .as_ref()
                .unwrap()
                .clauses
                .iter()
                .position(|row| row.clause == discard)
                .unwrap();
            act(&mut g, Action::ChooseCastCost { clause: idx as u16 });
            reject(&mut g, wrong_name.clone());
            let object = g.object_ref(named);
            act(&mut g, Action::ChooseAdditionalCost { object });
        }
        pay_clause(&mut g, CastCostClause::Mana, None);
        for id in [named, land, land2] {
            assert_eq!(g.object_view(id).zone, Zone::Graveyard);
        }
        assert_eq!(g.object_view(wrong).zone, Zone::Hand);
        let before = g.state.players[p.index()].cards_drawn_this_turn;
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, before + 2);
    }
}

const COMPOUND_SPELL: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::draw(2)]),
    extras: &rustmage_core::cards::authored::CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::SacrificeAndDiscardCard,
            filter: SacrificeFilter::CREATURE,
        }),
        ..rustmage_core::cards::authored::CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn spell_discard_and_sacrifice_require_both_materials_and_preserve_ordered_choices() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &COMPOUND_SPELL)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    let creature = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let opposing_creature = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let opposing_hand = put(&mut g, p.other(), "Island", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 0];
    let cast = Action::AnnounceCast { card: spell };
    assert!(!g.legal_actions().contains(&cast));
    reject(&mut g, cast.clone());

    let hand = put(&mut g, p, "Forest", Zone::Hand);
    let mut no_sacrifice = g.clone();
    no_sacrifice.move_object(creature, Zone::Exile);
    reject(&mut no_sacrifice, cast.clone());
    let mut no_mana = g.clone();
    no_mana.state.players[p.index()].mana[3] = 0;
    reject(&mut no_mana, cast.clone());

    let cast_index = g.legal_actions().iter().position(|a| *a == cast).unwrap();
    let mut indexed = g.clone();
    indexed
        .apply_index(p, indexed.revision(), cast_index)
        .unwrap();
    act(&mut g, cast);
    assert_eq!(g.snapshot(), indexed.snapshot());

    let checkpoint = g.snapshot();
    let sacrifice = CastCostClause::Additional;
    let discard = CastCostClause::PrintedDiscard {
        name: None,
        selected: None,
    };
    for [(first, first_material, wrong), (second, second_material, _)] in [
        [
            (sacrifice, creature, opposing_creature),
            (discard, hand, opposing_hand),
        ],
        [
            (discard, hand, opposing_hand),
            (sacrifice, creature, opposing_creature),
        ],
    ] {
        g.restore(&checkpoint).unwrap();
        act(&mut g, Action::BeginOrderedCosts);
        let first_index = g
            .state
            .announcing
            .as_ref()
            .unwrap()
            .cast_costs
            .as_ref()
            .unwrap()
            .clauses
            .iter()
            .position(|r| r.clause == first)
            .unwrap();
        act(
            &mut g,
            Action::ChooseCastCost {
                clause: first_index as u16,
            },
        );
        let wrong = Action::ChooseAdditionalCost {
            object: g.object_ref(wrong),
        };
        assert!(!g.legal_actions().contains(&wrong));
        reject(&mut g, wrong);
        let material = Action::ChooseAdditionalCost {
            object: g.object_ref(first_material),
        };
        let mut indexed = g.clone();
        let material_index = g
            .legal_actions()
            .iter()
            .position(|a| *a == material)
            .unwrap();
        indexed
            .apply_index(p, indexed.revision(), material_index)
            .unwrap();
        act(&mut g, material);
        assert_eq!(g.snapshot(), indexed.snapshot());
        assert_eq!(g.object_view(first_material).zone, Zone::Graveyard);

        pay_clause(&mut g, second, Some(second_material));
        pay_clause(&mut g, CastCostClause::Mana, None);
        assert_eq!(g.object_view(second_material).zone, Zone::Graveyard);
        assert_eq!(g.object_view(opposing_creature).zone, Zone::Battlefield);
        assert_eq!(g.object_view(opposing_hand).zone, Zone::Hand);
        let before = g.state.players[p.index()].cards_drawn_this_turn;
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, before + 2);
    }
}

#[test]
fn compound_spell_material_menus_share_one_funding_witness() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &COMPOUND_SPELL)]);
    let p = Player::P0;
    let mut narrow_work = [[0; 2]; 2];
    for width in [24, 96] {
        let mut g = scenario(p);
        let spell = put(&mut g, p, "Shock", Zone::Hand);
        let donors = (0..width)
            .map(|_| put(&mut g, p, "Grizzly Bears", Zone::Battlefield))
            .collect::<Vec<_>>();
        let cards = (0..width)
            .map(|_| put(&mut g, p, "Forest", Zone::Hand))
            .collect::<Vec<_>>();
        let opposing = put(&mut g, p.other(), "Forest", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card: spell });
        act(&mut g, Action::BeginOrderedCosts);
        let checkpoint = g.snapshot();

        for (order, (clause, expected)) in [
            (CastCostClause::Additional, &donors),
            (
                CastCostClause::PrintedDiscard {
                    name: None,
                    selected: None,
                },
                &cards,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            g.restore(&checkpoint).unwrap();
            let index = g
                .state
                .announcing
                .as_ref()
                .unwrap()
                .cast_costs
                .as_ref()
                .unwrap()
                .clauses
                .iter()
                .position(|row| row.clause == clause)
                .unwrap();
            act(
                &mut g,
                Action::ChooseCastCost {
                    clause: index as u16,
                },
            );
            Game::take_sacrifice_prohibition_provider_rows();
            let actions = g.legal_actions();
            let rows = Game::take_sacrifice_prohibition_provider_rows();
            assert!(
                rows <= 6 * g.state.objects.len(),
                "{clause:?} at width {width} examined {rows} sacrifice providers",
            );
            let offered = actions
                .iter()
                .filter_map(|action| match action {
                    Action::ChooseAdditionalCost { object } => Some(object.card),
                    _ => None,
                })
                .collect::<Vec<_>>();
            assert_eq!(offered, *expected, "{clause:?} at width {width}");

            let object = g.object_ref(opposing);
            reject(&mut g, Action::ChooseAdditionalCost { object });
            let action = Action::ChooseAdditionalCost {
                object: g.object_ref(*expected.last().unwrap()),
            };
            let position = actions.iter().position(|row| *row == action).unwrap();
            let work = [false, true].map(|by_index| {
                let can_pay = |allowance| {
                    let mut branch = g.clone();
                    Game::limit_next_legality_check(allowance);
                    if by_index {
                        branch.apply_index(p, branch.revision(), position).is_ok()
                    } else {
                        branch.apply(p, action.clone()).is_ok()
                    }
                };
                let (mut low, mut high) = (0, 1 << 18);
                assert!(
                    can_pay(high),
                    "{clause:?} at width {width}, indexed {by_index}"
                );
                while low < high {
                    let middle = (low + high) / 2;
                    if can_pay(middle) {
                        high = middle;
                    } else {
                        low = middle + 1;
                    }
                }
                low
            });
            if width == 24 {
                narrow_work[order] = work;
            } else {
                assert!(
                    work.into_iter()
                        .zip(narrow_work[order])
                        .all(|(wide, narrow)| wide <= 5 * narrow),
                    "{clause:?} at width {width} needs {work:?} raw/index work, compared with {:?} at width 24",
                    narrow_work[order],
                );
            }
            println!("{clause:?} at width {width} uses raw/index work {work:?}");
            let mut indexed = g.clone();
            Game::limit_next_legality_check(work[1]);
            indexed
                .apply_index(p, indexed.revision(), position)
                .unwrap();
            Game::limit_next_legality_check(work[0]);
            act(&mut g, action);
            assert_eq!(g.snapshot(), indexed.snapshot());
        }
    }
}

const SACRIFICE_PROHIBITOR: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledPermanentsCannotBeSacrificed],
    }],
    ..CardRules::EMPTY
};

#[test]
fn compound_spell_material_handoff_preserves_the_late_exact_donor() {
    let provider = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::Shock, &COMPOUND_SPELL),
        (provider, &SACRIFICE_PROHIBITOR),
    ]);
    let p = Player::P0;
    for width in [16, 17] {
        let mut g = scenario(p);
        let spell = put(&mut g, p, "Shock", Zone::Hand);
        let hand = put(&mut g, p, "Forest", Zone::Hand);
        let donors = (0..width)
            .map(|_| put(&mut g, p, "Grizzly Bears", Zone::Battlefield))
            .collect::<Vec<_>>();
        let provider = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        let cast = Action::AnnounceCast { card: spell };
        let mut controlled = g.clone();
        let provider_object = controlled.object_ref(provider);
        controlled.record_control(provider_object, p, None);
        assert!(!controlled.legal_actions().contains(&cast));
        reject(&mut controlled, cast.clone());

        act(&mut g, cast);
        act(&mut g, Action::BeginOrderedCosts);
        let index = g
            .state
            .announcing
            .as_ref()
            .unwrap()
            .cast_costs
            .as_ref()
            .unwrap()
            .clauses
            .iter()
            .position(|row| row.clause == CastCostClause::Additional)
            .unwrap();
        act(
            &mut g,
            Action::ChooseCastCost {
                clause: index as u16,
            },
        );

        let menu = g.legal_action_space();
        assert_eq!(menu.manual_actions, width == 17);
        let offered = menu
            .choices
            .iter()
            .filter_map(|action| match action {
                Action::ChooseAdditionalCost { object } => Some(object.card),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(offered, donors[..16]);
        let last = *donors.last().unwrap();
        let raw = Action::ChooseAdditionalCost {
            object: g.object_ref(last),
        };
        assert_eq!(menu.choices.contains(&raw), width == 16);
        act(&mut g, raw);
        assert_eq!(g.object_view(last).zone, Zone::Graveyard);

        pay_clause(
            &mut g,
            CastCostClause::PrintedDiscard {
                name: None,
                selected: None,
            },
            Some(hand),
        );
        pay_clause(&mut g, CastCostClause::Mana, None);
        assert_eq!(g.object_view(hand).zone, Zone::Graveyard);
        assert_eq!(g.object_view(provider).zone, Zone::Battlefield);
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
    }
}

const LAND_MANA_GRANT: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::TapMana {
            recipients: ManaRecipients::Controlled(2),
            condition: None,
            production: ManaProduction::Fixed([0, 0, 0, 0, 0, 1]),
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn funded_compound_spell_menus_do_not_scan_mana_grants_for_each_recipient() {
    let provider = Card::from_name("Hill Giant").unwrap();
    let _rules =
        fixture_rules::activate(&[(Card::Shock, &COMPOUND_SPELL), (provider, &LAND_MANA_GRANT)]);
    let p = Player::P0;
    for (donors, providers) in [(24, 24), (72, 72)] {
        let mut g = scenario(p);
        let spell = put(&mut g, p, "Shock", Zone::Hand);
        put(&mut g, p, "Forest", Zone::Hand);
        let eligible = (0..donors)
            .map(|_| put(&mut g, p, "Grizzly Bears", Zone::Battlefield))
            .collect::<Vec<_>>();
        for _ in 0..providers {
            put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        }
        act(&mut g, Action::AnnounceCast { card: spell });
        act(&mut g, Action::BeginOrderedCosts);
        let index = g
            .state
            .announcing
            .as_ref()
            .unwrap()
            .cast_costs
            .as_ref()
            .unwrap()
            .clauses
            .iter()
            .position(|row| row.clause == CastCostClause::Additional)
            .unwrap();
        act(
            &mut g,
            Action::ChooseCastCost {
                clause: index as u16,
            },
        );

        Game::take_mana_grant_provider_rows();
        let menu = g.legal_action_space();
        let rows = Game::take_mana_grant_provider_rows();
        assert!(
            rows <= providers,
            "{donors} donors and {providers} mana providers examined {rows} grant rows",
        );
        assert!(!menu.manual_actions);
        let offered = menu
            .choices
            .iter()
            .filter_map(|action| match action {
                Action::ChooseAdditionalCost { object } => Some(object.card),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(offered, eligible);
        let last = *eligible.last().unwrap();
        let object = g.object_ref(last);
        act(&mut g, Action::ChooseAdditionalCost { object });
        assert_eq!(g.object_view(last).zone, Zone::Graveyard);
    }
}
