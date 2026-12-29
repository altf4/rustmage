pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Filtered {
                base: &TargetRule::your_permanent(ARTIFACT_KIND),
                predicate: &TargetPredicate::Subtype("Equipment"),
            }),
            TargetSpec::one(TargetRule::YOUR_CREATURE),
        ]),
        program: &[
            Instruction::may(1),
            Instruction::AttachEquipmentByGroups {
                equipment: 0,
                recipient: 1,
            },
        ],
    }],
    ..CardRules::EMPTY
};
