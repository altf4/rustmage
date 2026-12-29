pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(19)),
        &[
            Instruction::may(1),
            Instruction::TapOrUntap,
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
