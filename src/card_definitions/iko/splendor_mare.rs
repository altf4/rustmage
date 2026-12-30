pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::LIFELINK,
    activated: &[ActivatedAbility::cycling(ManaCost::with_symbols(
        1,
        &[ChoiceColor::White],
    ))],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCycled,
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::Lifelink,
            1,
        )],
    }],
    ..CardRules::EMPTY
};
