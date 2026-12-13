pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfTargeted {
                relation: CastRelation::Any,
                spells_only: true,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::SacrificeSource],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: TargetPlan::NONE,
            program: &[Instruction::Learn],
        },
    ],
    ..CardRules::EMPTY
};
