pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule {
            kinds: ENCHANTMENT_KIND,
            ..DepartureRule::YOUR_PERMANENT_DIES
        },
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            1,
        )],
    )],
    keywords: Keywords::VIGILANCE,
    ..CardRules::EMPTY
};
