pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1 | 64)),
        &[Instruction::Exile, Instruction::surveil(1)],
    ),
    ..CardRules::EMPTY
};
