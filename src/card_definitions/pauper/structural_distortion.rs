pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(18)),
        &[Instruction::Exile, Instruction::DamageTargetController(2)],
    ),
    ..CardRules::EMPTY
};
