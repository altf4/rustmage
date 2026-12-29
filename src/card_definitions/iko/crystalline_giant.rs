pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        &[Instruction::PutRandomMissingCounter(&[
            CounterKind::Flying,
            CounterKind::FirstStrike,
            CounterKind::Deathtouch,
            CounterKind::Hexproof,
            CounterKind::Lifelink,
            CounterKind::Menace,
            CounterKind::Reach,
            CounterKind::Trample,
            CounterKind::Vigilance,
            CounterKind::PlusOne,
        ])],
    )],
    ..CardRules::EMPTY
};
