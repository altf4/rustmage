pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(16 | 32)),
        &[Instruction::Exile, Instruction::draw(1)],
    ),
    ..CardRules::EMPTY
};
