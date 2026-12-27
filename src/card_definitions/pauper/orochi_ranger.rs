pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceDealtCombatDamageToCreature,
        targets: TargetPlan::NONE,
        program: &[Instruction::TapEventObjectAndSkipNextUntap],
    }],
    ..CardRules::EMPTY
};
