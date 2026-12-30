pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE_OR_PLANESWALKER),
        &[Instruction::EXILE, Instruction::surveil(1)],
    ),
    ..CardRules::EMPTY
};
