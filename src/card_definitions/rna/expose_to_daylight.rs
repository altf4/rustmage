pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(16 | 32)),
        &[Instruction::DESTROY, Instruction::scry(1)],
    ),
    ..CardRules::EMPTY
};
