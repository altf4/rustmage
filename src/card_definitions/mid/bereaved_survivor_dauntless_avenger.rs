pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule::YOUR_OTHER_CREATURE_DIES),
        targets: TargetPlan::NONE,
        program: &[Instruction::TransformSource],
    }],
    ..CardRules::EMPTY
};
