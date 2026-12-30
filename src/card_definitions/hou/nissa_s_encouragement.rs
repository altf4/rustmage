// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SearchLibraryGraveyardDifferentNames(
            SearchSpec::reveal_to_hand(
                SearchFilter::AnyOf(&[
                    SearchFilter::Name("Forest"),
                    SearchFilter::Name("Brambleweft Behemoth"),
                    SearchFilter::Name("Nissa, Genesis Mage"),
                ]),
                3,
            ),
        )],
    ),
    ..CardRules::EMPTY
};
