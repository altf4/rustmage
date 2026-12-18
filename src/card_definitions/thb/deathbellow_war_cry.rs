pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SearchDifferentNames(SearchSpec {
            filter: SearchFilter::AllOf(&[
                SearchFilter::Creature,
                SearchFilter::Subtype("Minotaur"),
            ]),
            maximum: 4,
            destination: SearchDestination::Battlefield,
            tapped: false,
            reveal: false,
        })],
    ),
    ..CardRules::EMPTY
};
