pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::PlusOne,
            2,
        )],
    }],
    activated: &[ActivatedAbility::unearth(ManaCost::with_symbols(
        2,
        &[ChoiceColor::Green; 2],
    ))],
    ..CardRules::EMPTY
};
