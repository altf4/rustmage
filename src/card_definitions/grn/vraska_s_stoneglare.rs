// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::DestroyTargetGainLifeEqualToughness,
            Instruction::May { skip: 1 },
            Instruction::SearchLibraryAndOrGraveyardToHand(SearchFilter::Name(
                "Vraska, Regal Gorgon",
            )),
        ],
    ),
    ..CardRules::EMPTY
};
