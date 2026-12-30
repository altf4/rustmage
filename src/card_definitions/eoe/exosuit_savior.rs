pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(
            1,
            TargetRule::Object(ObjectTarget {
                other: true,
                ..ObjectTarget::YOURS
            }),
        ),
        program: &[Instruction::RETURN_TO_HAND],
    }],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
