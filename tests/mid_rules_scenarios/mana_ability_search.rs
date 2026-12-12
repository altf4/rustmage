use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const SEARCH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Search(SearchSpec {
            filter: SearchFilter::AnyOf(&[
                SearchFilter::AllOf(&[SearchFilter::Artifact, SearchFilter::HasManaAbility]),
                SearchFilter::BasicLand,
            ]),
            maximum: 1,
            destination: SearchDestination::Hand,
            reveal: true,
            tapped: false,
        })],
    ),
    ..CardRules::EMPTY
};

#[test]
fn library_mana_ability_filters_include_triggered_mana_and_exclude_replacements() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &SEARCH)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let rock = put(&mut g, p, "Honored Heirloom", Zone::Library);
    let basic = put(&mut g, p, "Island", Zone::Library);
    let mana_trigger = put(&mut g, p, "Roxanne, Starfall Savant", Zone::Library);
    let multiplier = put(&mut g, p, "Virtue of Strength", Zone::Library);
    let nonmana = put(&mut g, p, "Short Bow", Zone::Library);
    let creature = put(&mut g, p, "Llanowar Elves", Zone::Library);
    assert!(g.card_search_filter_matches(SearchFilter::HasManaAbility, p, mana_trigger));
    assert!(!g.card_search_filter_matches(SearchFilter::HasManaAbility, p, multiplier));
    let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
    cast(&mut g, spell, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert!(
        g.legal_actions()
            .contains(&Action::ChooseSearch { card: basic })
    );
    for id in [mana_trigger, multiplier, nonmana, creature] {
        reject(&mut g, Action::ChooseSearch { card: id });
    }
    assert!(g.observe(p.other()).search_choice.is_none());
    act(&mut g, Action::ChooseSearch { card: rock });
    act(&mut g, Action::FinishSearch);
    assert_eq!(g.object_view(rock).zone, Zone::Hand);
}
