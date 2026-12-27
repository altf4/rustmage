pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::DrawForOwnLibraryEntry {
                normal: 1,
                library: 2,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfTargeted {
                relation: CastRelation::Any,
                spells_only: true,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::ShuffleSourceIntoOwnerLibrary],
        },
    ],
    ..CardRules::EMPTY
};
