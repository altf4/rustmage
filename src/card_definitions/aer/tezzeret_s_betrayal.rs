// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::Destroy,
            Instruction::SearchLibraryAndOrGraveyardToHand(SearchFilter::Name(
                "Tezzeret, Master of Metal",
            )),
        ],
    ),
    ..CardRules::EMPTY
};
