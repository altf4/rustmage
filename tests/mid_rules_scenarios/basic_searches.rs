use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const DESTROY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 2,
            relation: 1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        &[
            Instruction::Destroy,
            Instruction::EachPlayerSearchesForBasicLand,
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn both_searches_are_compulsory_and_private_before_the_lands_enter_together() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &DESTROY)]);
    for active in [Player::P0, Player::P1] {
        let other = active.other();
        let mut g = scenario(active);
        let indestructible = put(&mut g, other, "Evolving Wilds", Zone::Battlefield);
        g.state.objects[indestructible as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
        let first = put(&mut g, active, "Island", Zone::Library);
        let second = put(&mut g, other, "Mountain", Zone::Library);
        let spell = spawn(&mut g, active, Card::Divination, Zone::Hand);
        cast(&mut g, spell, Some(Target::Card(indestructible)));
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        assert!(g.on_battlefield(indestructible));
        assert_eq!(g.actor(), Some(active));
        reject(&mut g, Action::ChooseOptional { accept: false });
        let start = g.snapshot();
        act(&mut g, Action::ChooseSearch { card: first });
        act(&mut g, Action::FinishSearch);
        assert_eq!(g.object_view(first).zone, Zone::Library);
        assert_eq!(g.actor(), Some(other));
        let ref_first = g.object_ref(first);
        assert_eq!(
            g.observe(active)
                .optional_search_sequence
                .unwrap()
                .simultaneous
                .unwrap()[active.index()],
            Some(ref_first)
        );
        assert_eq!(
            g.observe(other)
                .optional_search_sequence
                .unwrap()
                .simultaneous
                .unwrap(),
            [None; 2]
        );
        reject(&mut g, Action::ChooseSearch { card: first });
        act(&mut g, Action::ChooseSearch { card: second });
        let mut indexed = g.clone();
        let i = indexed
            .legal_actions()
            .iter()
            .position(|a| *a == Action::FinishSearch)
            .unwrap();
        indexed.apply_index(other, indexed.revision(), i).unwrap();
        act(&mut g, Action::FinishSearch);
        assert_eq!(g.snapshot(), indexed.snapshot());
        settle(&mut g);
        for id in [first, second] {
            assert!(g.on_battlefield(id));
            assert!(!g.object_view(id).tapped);
        }
        g.restore(&start).unwrap();
        let mut expected = g.clone();
        expected.shuffle_library_cards(active);
        expected.shuffle_library_cards(other);
        act(&mut g, Action::FinishSearch);
        act(&mut g, Action::FinishSearch);
        settle(&mut g);
        assert_eq!(g.state.rng, expected.state.rng);
        assert_eq!(
            g.state.players[0].library,
            expected.state.players[0].library
        );
        assert_eq!(
            g.state.players[1].library,
            expected.state.players[1].library
        );
        assert!(g.on_battlefield(indestructible));
    }
}
