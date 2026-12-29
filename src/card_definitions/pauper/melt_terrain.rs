pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::LAND),
        &[Instruction::DESTROY, Instruction::DamageTargetController(2)],
    ),
    ..CardRules::EMPTY
};
