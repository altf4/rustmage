pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Any), &[Instruction::Damage(7)]),
    ..CardRules::EMPTY
};
