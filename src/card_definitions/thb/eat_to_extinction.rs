pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1 | PLANESWALKER_KIND)),
        &[Instruction::Exile, Instruction::surveil(1)],
    ),
    ..CardRules::EMPTY
};
