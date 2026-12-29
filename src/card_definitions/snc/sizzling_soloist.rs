// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OtherCreatureEntersYou,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[
            Instruction::PreventTargetsBlockingThisTurn,
            Instruction::IfThisAbilityResolutionNumber { number: 2, skip: 1 },
            Instruction::RequireTargetsAttackNextControllerCombat,
        ],
    }],
    ..CardRules::EMPTY
};
