pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::draw(4)]),
    activated: &[ActivatedAbility::cycling(generic(1))],
    ..CardRules::EMPTY
};
