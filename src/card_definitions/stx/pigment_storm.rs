pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::DamageTargetExcessToController(5)],
    ),
    ..CardRules::EMPTY
};
