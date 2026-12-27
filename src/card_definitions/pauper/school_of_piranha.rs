pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayMana {
                cost: ManaCost {
                    generic: 1,
                    colored: [0, 1, 0, 0, 0, 0],
                },
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::SacrificeSourceByController,
        ],
    }],
    ..CardRules::EMPTY
};
