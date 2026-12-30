pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SourceDealtCombatDamageToCreature,
        &[Instruction::TapEventObjectAndSkipNextUntap],
    )],
    ..CardRules::EMPTY
};
