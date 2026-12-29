pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(19)),
        &[Instruction::may(1), Instruction::TapOrUntap],
    ),
    ..CardRules::EMPTY
};
