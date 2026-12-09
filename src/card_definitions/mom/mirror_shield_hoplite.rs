pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OncePerTurn(
            &TriggerCondition::ControlledCreatureTargetedByBackup,
        ),
        targets: TargetPlan::NONE,
        program: &[Instruction::CopyRelatedTriggeredAbility],
    }],
    ..CardRules::EMPTY
};
