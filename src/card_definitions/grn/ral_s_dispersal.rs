pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::may(1),
            Instruction::SearchLibraryAndOrGraveyardToHand(SearchFilter::Name(
                "Ral, Caller of Storms",
            )),
        ],
    ),
    ..CardRules::EMPTY
};
