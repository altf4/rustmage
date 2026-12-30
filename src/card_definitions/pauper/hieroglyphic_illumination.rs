pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::draw(2)]),
    activated: &[ActivatedAbility::cycling(ManaCost::BLUE)],
    ..CardRules::EMPTY
};
