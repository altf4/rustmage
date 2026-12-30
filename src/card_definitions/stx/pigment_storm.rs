pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::DamageTargetExcessToController(5)],
    ),
    ..CardRules::EMPTY
};
