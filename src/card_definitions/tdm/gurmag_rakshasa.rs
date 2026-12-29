// Source-audited direct typed definition; see the paired provenance record.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::OPPOSING_CREATURE),
            TargetSpec::one(TargetRule::YOUR_CREATURE),
        ]),
        program: &[
            Instruction::grow(Subject::Targets, -2, -2),
            Instruction::SelectGroup(1),
            Instruction::grow(Subject::Targets, 2, 2),
        ],
    }],
    ..CardRules::EMPTY
};
