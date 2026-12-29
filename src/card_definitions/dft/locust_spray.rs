// Direct typed obligations reviewed against complete Oracle and pinned XMage.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, -1, -1)],
    ),
    activated: &[ActivatedAbility::cycling(ManaCost::BLACK)],
    ..CardRules::EMPTY
};
