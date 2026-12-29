// Flash entry creates an exact-source resolution effect with its printed duration.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(1, TargetRule::CREATURE),
        program: &[
            Instruction::Tap(Subject::Targets),
            Instruction::RemoveTargetAbilitiesUntilSourceLeaves,
        ],
    }],
    keywords: Keywords::FLYING.union(Keywords::FLASH),
    ..CardRules::EMPTY
};
