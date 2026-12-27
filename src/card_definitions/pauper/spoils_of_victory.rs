pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Search(SearchSpec {
            filter: SearchFilter::AnyOf(&[
                SearchFilter::Subtype("Plains"),
                SearchFilter::Subtype("Island"),
                SearchFilter::Subtype("Swamp"),
                SearchFilter::Subtype("Mountain"),
                SearchFilter::Subtype("Forest"),
            ]),
            maximum: 1,
            destination: SearchDestination::Battlefield,
            tapped: false,
            reveal: false,
        })],
    ),
    ..CardRules::EMPTY
};
