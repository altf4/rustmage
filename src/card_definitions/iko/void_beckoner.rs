pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(8, 8),
    keywords: Keywords::DEATHTOUCH,
    activated: &[ActivatedAbility::cycling(ManaCost::with_symbols(
        2,
        &[ChoiceColor::Black],
    ))],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCycled,
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::Deathtouch,
            1,
        )],
    }],
    ..CardRules::EMPTY
};
