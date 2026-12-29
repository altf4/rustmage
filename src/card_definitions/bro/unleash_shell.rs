pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE_OR_PLANESWALKER),
        &[
            Instruction::damage(5),
            Instruction::DamageTargetController(2),
        ],
    ),
    ..CardRules::EMPTY
};
