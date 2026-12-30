// Typed rules from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ChooseOwnedExiledOrOutsideCardToHand(
            SearchFilter::Subtype("Eldrazi"),
        )],
    ),
    ..CardRules::EMPTY
};
