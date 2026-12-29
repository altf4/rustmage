pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(2)),
        &[Instruction::DESTROY, Instruction::DamageTargetController(2)],
    ),
    ..CardRules::EMPTY
};
