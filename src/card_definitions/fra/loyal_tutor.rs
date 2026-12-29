// Directly authored from the complete pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::search(SearchSpec {
            filter: SearchFilter::Kinds(PLANESWALKER_KIND),
            maximum: 1,
            destination: SearchDestination::Top,
            tapped: false,
            reveal: true,
        })],
    ),
    ..CardRules::EMPTY
};
