use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            colored: [0, 2, 2, 0, 0, 0],
            mana_component: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ExileGraveyardLinkedPositiveX(None),
                filter: SacrificeFilter {
                    keywords: Keywords::NONE,
                    source_only: false,
                    kinds: 1,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
            }),
            ..ActivationCost::ZERO
        },
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cycling: false,
        exhaust: false,
        sorcery: true,
        once_per_turn: false,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ActivationXWithMinimum {
                symbols: 1,
                minimum: 1,
            },
            Instruction::GainLifeScaled(
                PlayerSet::Controller,
                AmountValue::LinkedExileCardsOfKinds(1),
            ),
        ],
    }],
    ..CardRules::EMPTY
};

fn choose_clause(g: &mut Game, clause: CastCostClause) {
    let payment = g
        .state
        .announcing
        .as_ref()
        .unwrap()
        .cast_costs
        .as_ref()
        .unwrap();
    let index = payment
        .clauses
        .iter()
        .position(|entry| !entry.paid && entry.clause == clause)
        .unwrap();
    act(
        g,
        Action::ChooseCastCost {
            clause: index as u16,
        },
    );
}

#[test]
fn exact_positive_x_links_only_the_creatures_exiled_by_the_activation() {
    let _r = fixture_rules::activate(&[(Card::HillGiant, &RULES)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let source = spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
    let ability = Action::AnnounceActivate {
        card: source,
        ability: 0,
        counter_payment: Counters::default(),
    };
    g.state.players[p.index()].mana = [0, 2, 2, 0, 0, 4];
    let land = put(&mut g, p, "Island", Zone::Graveyard);
    let foreign = put(&mut g, p.other(), "Grizzly Bears", Zone::Graveyard);
    reject(&mut g, ability.clone());
    let first = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let second = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    act(&mut g, ability);
    reject(&mut g, Action::ChooseX { value: 0 });
    reject(&mut g, Action::ChooseX { value: 3 });
    act(&mut g, Action::ChooseX { value: 2 });
    let before = g.snapshot();
    act(&mut g, Action::BeginOrderedCosts);
    choose_clause(&mut g, CastCostClause::Additional);
    let select = |g: &Game, id| Action::ChooseAdditionalCost {
        object: g.object_ref(id),
    };
    for bad in [land, foreign] {
        let invalid = select(&g, bad);
        reject(&mut g, invalid);
    }
    let pick = select(&g, first);
    act(&mut g, pick.clone());
    reject(&mut g, pick);
    let payment = Action::PayCosts {
        payment: [0, 2, 2, 0, 0, 2],
    };
    reject(&mut g, payment.clone());
    assert_eq!(g.object_view(first).zone, Zone::Graveyard);
    let pick = select(&g, second);
    act(&mut g, pick);
    choose_clause(&mut g, CastCostClause::Mana);
    let index = g
        .legal_actions()
        .iter()
        .position(|a| a == &payment)
        .unwrap();
    let mut indexed = g.clone();
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    act(&mut g, payment);
    assert_eq!(g.snapshot(), indexed.snapshot());
    assert_eq!(g.state.stack.last().unwrap().x, Some(2));
    for id in [first, second] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 22);
    indexed.move_object(first, Zone::Hand);
    settle(&mut indexed);
    assert_eq!(indexed.state.players[p.index()].life, 21);
    indexed.restore(&before).unwrap();
    assert_eq!(indexed.object_view(first).zone, Zone::Graveyard);
}
