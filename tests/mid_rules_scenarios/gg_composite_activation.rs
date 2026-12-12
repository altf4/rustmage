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
