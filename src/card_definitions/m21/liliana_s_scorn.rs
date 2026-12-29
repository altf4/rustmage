pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::Destroy,
            Instruction::SearchLibraryAndOrGraveyardToHand(SearchFilter::Name(
                "Liliana, Death Mage",
            )),
        ],
    ),
    ..CardRules::EMPTY
};
