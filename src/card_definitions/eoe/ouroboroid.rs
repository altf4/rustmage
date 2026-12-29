pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        &[Instruction::affect_group(
            BattlefieldGroup::YOUR_CREATURES,
            BattlefieldGroupEffect::AddCounters {
                kind: CounterKind::PlusOne,
                amount: AmountValue::SourcePower,
                remember: false,
            },
        )],
    )],
    ..CardRules::EMPTY
};
