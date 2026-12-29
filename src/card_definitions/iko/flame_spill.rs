pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::DamageTargetExcessToController(4)],
    ),
    ..CardRules::EMPTY
};
