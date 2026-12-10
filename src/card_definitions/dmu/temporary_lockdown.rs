pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileBattlefieldUntilSourceLeaves {
            filters: &[BattlefieldFilter {
                kinds: 0,
                relation: -1,
                nonland: true,
                tapped: None,
                without: Keywords::NONE,
                subtype: None,
                max_mana: 2,
            }],
        }],
    }],
    ..CardRules::EMPTY
};
