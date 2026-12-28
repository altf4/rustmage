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
                    kinds: 0,
                    subtype: Some("Vampire"),
                    keywords: Keywords::NONE,
                    other: false,
                    nonland: false,
                    tokens: None,
                    source_only: false,
                    artifact_enchantment_or_token: false,
                },
            }),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 2)],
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
