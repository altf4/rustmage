pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttackWith {
            filter: AttackerFilter::Any,
            minimum: 2,
            exact: true,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::TransformSource],
    }],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
