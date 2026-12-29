// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::Filtered {
            base: &TargetRule::YOUR_CREATURE,
            predicate: &TargetPredicate::AttackingAlone,
        }),
        &[
            Instruction::grow(Subject::Targets, 1, 0),
            Instruction::gain_life(1),
        ],
    )],
    ..CardRules::EMPTY
};
