pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::YOUR_CREATURE),
            TargetSpec::one(TargetRule::OPPOSING_CREATURE),
        ]),
        &[
            Instruction::grow(Subject::Targets, 2, 0),
            Instruction::power_damage(&[0], 1),
        ],
    ),
    extras: &CardExtras {
        collect_evidence: Some((6, 2)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
