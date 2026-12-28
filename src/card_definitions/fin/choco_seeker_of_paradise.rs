pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::ControlledSubtypeAttackDeclaration("Bird"),
            targets: TargetPlan::NONE,
            program: &[Instruction::LookTopOneToHandThenLandsTapped(
                AmountValue::DeclaredAttackerCount,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::LandEntersYou,
            targets: TargetPlan::NONE,
            program: &[Instruction::grow(Subject::Source, 1, 0)],
        },
    ],
    ..CardRules::EMPTY
};
