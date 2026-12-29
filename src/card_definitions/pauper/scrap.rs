pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::ARTIFACT), &[Instruction::DESTROY]),
    activated: &[ActivatedAbility::cycling(generic(2))],
    ..CardRules::EMPTY
};
