pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1 | PLANESWALKER_KIND)),
        &[Instruction::Exile, Instruction::gain_life(2)],
    ),
    ..CardRules::EMPTY
};
