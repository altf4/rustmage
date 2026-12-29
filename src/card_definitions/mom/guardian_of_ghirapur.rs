pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(
            1,
            TargetRule::Object(ObjectTarget {
                kinds: CREATURE_KIND | ARTIFACT_KIND,
                other: true,
                ..ObjectTarget::YOURS
            }),
        ),
        program: &[Instruction::BlinkUntilEndStep { under_owner: true }],
    }],
    ..CardRules::EMPTY
};
