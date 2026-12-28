pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::NONE,
    activated: &ActivatedAbility::reconfigure(ManaCost {
        generic: 2,
        colored: [0, 0, 0, 0, 0, 0],
    }),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[Instruction::grow(Subject::Source, 2, 0)],
        },
        TriggeredAbility {
            condition: TriggerCondition::EquippedAttacks,
            targets: TargetPlan::NONE,
            program: &[Instruction::grow(Subject::Attached, 2, 0)],
        },
    ],
    ..CardRules::EMPTY
};
