pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::Player {
                opponent_only: false,
            },
            object(PLANESWALKER_KIND as u8),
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
