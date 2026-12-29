pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::PLAYER,
            TargetRule::PLANESWALKER,
        ])),
        &[
            Instruction::damage(4),
            Instruction::SearchRequiredLibraryAndOrGraveyardToHand(SearchFilter::Name(
                "Chandra, Bold Pyromancer",
            )),
        ],
    ),
    ..CardRules::EMPTY
};
