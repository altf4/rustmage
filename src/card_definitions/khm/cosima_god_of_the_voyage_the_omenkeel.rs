pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[
            Instruction::may_if(OptionalCondition::SourceInZone(TargetZone::Battlefield), 1),
            Instruction::ExileSourceWithLandfallReturn(CounterKind::Voyage),
        ],
    )],
    ..CardRules::EMPTY
};
