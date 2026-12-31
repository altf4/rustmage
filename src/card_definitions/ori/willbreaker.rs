pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledSpellOrAbilityTargetsOpposingCreature,
        &[Instruction::GainControlEventPermanentWhileSourceControlled],
    )],
    ..CardRules::EMPTY
};
