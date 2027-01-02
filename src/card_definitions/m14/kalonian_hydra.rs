pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::TRAMPLE,
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::PlusOne, 4)],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::attacks(&[Instruction::affect_group(
        BattlefieldGroup::YOUR_CREATURES,
        BattlefieldGroupEffect::DoubleCounters(CounterKind::PlusOne),
    )])],
    ..CardRules::EMPTY
};
