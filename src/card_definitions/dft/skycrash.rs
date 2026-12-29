// Direct typed obligations reviewed against complete Oracle and pinned XMage.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::ARTIFACT), &[Instruction::DESTROY]),
    activated: &[ActivatedAbility::cycling(ManaCost::RED)],
    ..CardRules::EMPTY
};
