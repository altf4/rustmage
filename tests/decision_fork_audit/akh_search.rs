use super::*;

const SEARCH_BLOCKER: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    extras: &CardExtras {
        opening_hand_battlefield: true,
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentLibrarySearchTopFour],
    }],
    ..CardRules::EMPTY
};

pub(super) fn exercise(audit: &mut Audit) {
    const SEARCH: CardRules = spell(&[Instruction::search_required(SearchSpec {
        filter: SearchFilter::Any,
        maximum: 6,
        destination: SearchDestination::Hand,
        tapped: false,
        reveal: false,
    })]);
    let mut t = Deal::new(&["Opt"])
        .other(&["Bear Cub"])
        .top(&["Island", "Plains", "Swamp", "Mountain", "Llanowar Elves"])
        .rules("Opt", &SEARCH)
        .rules("Bear Cub", &SEARCH_BLOCKER)
        .start(audit);
    t.resolve("Opt");
    assert_eq!(t.kind(), K::EffectSearch);
    let view = t.game().observe(P0).search_choice.unwrap();
    assert_eq!(view.cards.len(), 4);
    assert_eq!(view.minimum, 4);
    assert!(t.game().observe(P1).search_choice.is_none());
    for object in view.cards {
        t.act(Action::ChooseSearch {
            card: object.reference.card,
        });
    }
    t.act(Action::FinishSearch);
}
