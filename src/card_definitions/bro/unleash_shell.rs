pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1 | 64)),
        &[
            Instruction::damage(5),
            Instruction::DamageTargetController(2),
        ],
    ),
    ..CardRules::EMPTY
};
