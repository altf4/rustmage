// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SearchLibraryGraveyardDifferentNames(
            SearchSpec {
                filter: SearchFilter::AnyOf(&[
                    SearchFilter::Name("Forest"),
                    SearchFilter::Name("Brambleweft Behemoth"),
                    SearchFilter::Name("Nissa, Genesis Mage"),
                ]),
                maximum: 3,
                destination: SearchDestination::Hand,
                tapped: false,
                reveal: true,
            },
        )],
    ),
    ..CardRules::EMPTY
};
