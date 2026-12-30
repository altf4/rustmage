pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::gain_life(6)]),
    activated: &[ActivatedAbility::cycling(generic(2))],
    ..CardRules::EMPTY
};
