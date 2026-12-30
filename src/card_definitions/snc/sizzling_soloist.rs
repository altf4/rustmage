// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_OTHER_CREATURE_ENTERS,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[
            Instruction::prevent_blocking(Subject::Targets),
            Instruction::IfThisAbilityResolutionNumber { number: 2, skip: 1 },
            Instruction::RequireTargetsAttackNextControllerCombat,
        ],
    }],
    ..CardRules::EMPTY
};
