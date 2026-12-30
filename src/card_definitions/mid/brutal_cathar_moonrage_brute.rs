pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersOrTransforms,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::ExileUntilSourceLeaves(ExileFollowUp::None)],
    }],
    extras: &CardExtras {
        bound_face: Some(DayNight::Day),
        ..CardExtras::TRANSFORMING
    },
    ..CardRules::EMPTY
};
