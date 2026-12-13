//! Per-sacrifice cost reductions and cast timing are resolved before paying mana.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const SACRIFICE: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::SacrificeForGenericReductionBy(2),
            filter: SacrificeFilter {
                kinds: 1,
                source_only: false,
                other: false,
                tokens: None,
                nonland: false,
                keywords: Keywords::NONE,
                subtype: None,
                artifact_enchantment_or_token: false,
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const END_STEP: SpellReduction = SpellReduction {
    source_only: true,
    filter: CastFilter::Any,
    amount: SpellReductionAmount::Stat {
        value: StatValue::ControllerEndStep,
        factor: 2,
    },
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};
const TIMED: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(0, END_STEP)],
    }],
    extras: &CardExtras {
        cost_reductions: &[END_STEP],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn select_clause(g: &mut Game, wanted: CastCostClause) {
    let choices = g.observe(g.actor().unwrap()).cast_costs.unwrap();
    let clause = choices
        .clauses
        .iter()
        .position(|c| c.clause == wanted && !c.paid)
        .unwrap() as u16;
    act(g, Action::ChooseCastCost { clause });
}

#[test]
fn each_controlled_creature_can_reduce_two_and_excess_sacrifices_remain_legal() {
    let _scope = fixture_rules::activate(&[(Card::from_name("Hill Giant").unwrap(), &SACRIFICE)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let card = put(&mut game, p, "Hill Giant", Zone::Hand);
    let creature = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let rock = put(&mut game, p, "Short Bow", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let announce = Action::AnnounceCast { card };
    game.state.players[p.index()].mana = [0, 0, 0, 1, 0, 0];
    reject(&mut game, announce.clone());
    let two = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let three = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let mut lacks_red = game.clone();
    lacks_red.state.players[p.index()].mana = [0, 0, 0, 0, 0, 4];
    reject(&mut lacks_red, announce.clone());
    act(&mut game, announce);
    assert_eq!(
        game.x_choice().unwrap().intervals,
        vec![XInterval {
            minimum: 2,
            maximum: 3
        }]
    );
    reject(&mut game, Action::ChooseX { value: 1 });
    let checkpoint = game.snapshot();
    let mut indexed = game.clone();
    let action = Action::ChooseX { value: 3 };
    let ordinal = indexed
        .legal_actions()
        .iter()
        .position(|a| a == &action)
        .unwrap();
    indexed.apply_index(p, indexed.revision(), ordinal).unwrap();
    act(&mut game, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    for branch in [&mut game, &mut indexed] {
        act(branch, Action::BeginOrderedCosts);
        select_clause(branch, CastCostClause::Additional);
        for wrong in [rock, enemy] {
            let object = branch.object_ref(wrong);
            reject(branch, Action::ChooseAdditionalCost { object });
        }
        for id in [creature, two, three] {
            let object = branch.object_ref(id);
            act(branch, Action::ChooseAdditionalCost { object });
        }
        select_clause(branch, CastCostClause::Mana);
        pay(branch);
        assert_eq!(
            branch
                .state
                .stack
                .last()
                .unwrap()
                .paid_additional_cost
                .as_ref()
                .unwrap()
                .count,
            3
        );
        assert_eq!(
            branch.state.stack.last().unwrap().cast.unwrap().payment,
            [0, 0, 0, 1, 0, 0]
        );
        settle(branch);
        assert!(
            [creature, two, three]
                .iter()
                .all(|&id| branch.object_view(id).zone == Zone::Graveyard)
        );
    }
    indexed.restore(&checkpoint).unwrap();
    assert_eq!(indexed.object_view(creature).zone, Zone::Battlefield);
    assert!(
        indexed
            .legal_actions()
            .contains(&Action::ChooseX { value: 2 })
    );
}

#[test]
fn a_spell_can_apply_its_own_discount_only_in_its_casters_actual_end_step() {
    let card = Card::from_name("Big Score").unwrap();
    let _scope = fixture_rules::activate(&[(card, &TIMED)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let spell = spawn(&mut g, p, card, Zone::Hand);
        g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 1];
        let action = Action::AnnounceCast { card: spell };
        reject(&mut g, action.clone());
        g.state.active = p.other();
        g.begin_step(Step::End);
        reject(&mut g, action.clone());
        g.state.active = p;
        g.begin_step(Step::End);
        act(&mut g, action);
        pay(&mut g);
        assert_eq!(
            g.state.stack.last().unwrap().cast.unwrap().payment,
            [0, 0, 0, 1, 0, 1]
        );
        settle(&mut g);
    }
}
