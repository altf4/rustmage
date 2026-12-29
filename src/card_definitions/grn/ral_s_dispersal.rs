pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::ReturnToHand,
            Instruction::May { skip: 1 },
            Instruction::SearchLibraryAndOrGraveyardToHand(SearchFilter::Name(
                "Ral, Caller of Storms",
            )),
        ],
    ),
    ..CardRules::EMPTY
};
