pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledSpellDealsDamage,
        targets: TargetPlan::NONE,
        program: &[Instruction::TransformSource],
    }],
    ..CardRules::EMPTY
};
