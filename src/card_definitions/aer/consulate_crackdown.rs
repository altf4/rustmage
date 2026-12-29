pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileBattlefieldUntilSourceLeaves {
            filters: &[BattlefieldFilter {
                kinds: ARTIFACT_KIND,
                ..BattlefieldFilter::OPPONENTS
            }],
        }],
    }],
    ..CardRules::EMPTY
};
