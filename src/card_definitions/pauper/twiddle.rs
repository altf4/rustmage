pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(19)),
        &[Instruction::May { skip: 1 }, Instruction::TapOrUntap],
    ),
    ..CardRules::EMPTY
};
