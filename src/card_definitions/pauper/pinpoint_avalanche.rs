pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::DamageUnpreventable(4)],
    ),
    ..CardRules::EMPTY
};
