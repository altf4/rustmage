pub(in crate::cards) const RULES: CardRules = CardRules {
    // Both targets are required. Decide independently for each on resolution.
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::PERMANENT),
            TargetSpec::one(TargetRule::Grouped {
                base: &TargetRule::PERMANENT,
                constraint: TargetGroupConstraint::OtherThanGroup(0),
            }),
        ]),
        &[
            Instruction::may(1),
            Instruction::TapOrUntap,
            Instruction::SelectGroup(1),
            Instruction::may(1),
            Instruction::TapOrUntap,
            Instruction::Cipher { ability: 0 },
        ],
    ),
    triggers: &[TriggeredAbility::CIPHER],
    ..CardRules::EMPTY
};
