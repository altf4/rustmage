pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::up_to(
                2,
                TargetRule::Grouped {
                    base: &TargetRule::graveyard(0, TargetRelation::Any),
                    constraint: TargetGroupConstraint::SameGraveyard,
                },
            ),
            program: &[Instruction::ExileGraveTargetsLinked],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfLeaves,
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnLinkedExileToGraveyard],
        },
    ],
    ..CardRules::EMPTY
};
