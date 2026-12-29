pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        sorcery: true,
        once_per_turn: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::TAP,
            TargetPlan::exactly(
                2,
                TargetRule::Object(ObjectTarget {
                    other: true,
                    ..ObjectTarget::ANY
                }),
            ),
            &[Instruction::Untap(Subject::Targets)],
        )
    }],
    ..CardRules::EMPTY
};
