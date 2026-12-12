use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const DOUBLE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DoubleControlledTokenCreationThisTurn],
    ),
    ..CardRules::EMPTY
};
const CLUE: Card = Card::from_catalogue_id(5296);
const FOOD: Card = Card::from_catalogue_id(5264);
const CREATE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokens {
            token: CLUE,
            amount: 1,
            tapped: false,
        }],
    ),
    ..CardRules::EMPTY
};
const ADD: ReplacementSpec = ReplacementSpec::AddToken(FOOD);
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::Replacement(0, ADD)],
}];
const EXTRA: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: GROUPS,
    extras: &CardExtras {
        static_ability_groups: GROUPS,
        replacement_effects: &[ADD],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
fn count(g: &Game, p: Player, card: Card) -> usize {
    g.state
        .objects
        .iter()
        .filter(|o| {
            o.zone == Zone::Battlefield && o.controller == p && o.card == card && o.is_token()
        })
        .count()
}
fn cast_spell(g: &mut Game, p: Player, card: Card) {
    let id = spawn(g, p, card, Zone::Hand);
    cast(g, id, None);
    act(g, Action::Pass);
    act(g, Action::Pass);
}
#[test]
fn independent_resolved_doublers_fit_either_side_of_an_added_token_and_expire_at_cleanup() {
    let p = Player::P0;
    let opt = Card::from_name("Opt").unwrap();
    let _r = fixture_rules::activate(&[
        (Card::Shock, &DOUBLE),
        (opt, &CREATE),
        (Card::from_name("Ghost Vacuum").unwrap(), &EXTRA),
    ]);
    let mut g = scenario(p);
    cast_spell(&mut g, p, Card::Shock);
    cast_spell(&mut g, p, Card::Shock);
    let recorded = g.observe(p.other()).token_doublers;
    assert_eq!(recorded.len(), 2);
    assert_ne!(recorded[0].id, recorded[1].id);
    // Both generating spells have already left the stack. An opponent is unaffected.
    let mut other = g.clone();
    act(&mut other, Action::Pass);
    cast_spell(&mut other, p.other(), opt);
    settle(&mut other);
    assert_eq!(count(&other, p.other(), CLUE), 1);
    let source = put(&mut g, p, "Ghost Vacuum", Zone::Battlefield);
    let printed = Action::ChooseReplacement {
        source: g.object_ref(source),
        ability: 0,
    };
    cast_spell(&mut g, p, opt);
    let snapshot = g.snapshot();
    let first = Action::ChooseResolvedTokenReplacement {
        effect: recorded[0].id,
    };
    let second = Action::ChooseResolvedTokenReplacement {
        effect: recorded[1].id,
    };
    let index = g.legal_actions().iter().position(|a| a == &first).unwrap();
    let mut indexed = g.clone();
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    act(&mut g, first.clone());
    assert_eq!(g.snapshot(), indexed.snapshot());
    reject(&mut g, first.clone());
    act(&mut g, printed.clone());
    settle(&mut g);
    assert_eq!(count(&g, p, CLUE), 4);
    assert_eq!(count(&g, p, FOOD), 2);
    g.restore(&snapshot).unwrap();
    act(&mut g, printed);
    act(&mut g, second);
    settle(&mut g);
    assert_eq!(count(&g, p, CLUE), 4);
    assert_eq!(count(&g, p, FOOD), 4);
    g.finish_cleanup();
    assert!(g.observe(p).token_doublers.is_empty());
}
