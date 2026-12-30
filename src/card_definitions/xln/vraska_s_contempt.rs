pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE_OR_PLANESWALKER),
        &[Instruction::EXILE, Instruction::gain_life(2)],
    ),
    ..CardRules::EMPTY
};
