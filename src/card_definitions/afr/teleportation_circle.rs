pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_END_STEP,
        targets: TargetPlan::up_to(1, TargetRule::your_permanent(CREATURE_KIND | ARTIFACT_KIND)),
        program: &[Instruction::BlinkImmediately {
            counter: None,
            tapped: false,
        }],
    }],

    ..CardRules::EMPTY
};
