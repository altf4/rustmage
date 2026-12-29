pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1 | PLANESWALKER_KIND)),
        &[Instruction::damage(2), Instruction::ExileIfDiesThisTurn],
    ),
    ..CardRules::EMPTY
};
