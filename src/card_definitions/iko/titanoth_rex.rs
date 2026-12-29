pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(11, 11),
    keywords: Keywords::TRAMPLE,
    activated: &[ActivatedAbility::cycling(ManaCost::with_symbols(
        1,
        &[ChoiceColor::Green],
    ))],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCycled,
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::Trample,
            1,
        )],
    }],
    ..CardRules::EMPTY
};
