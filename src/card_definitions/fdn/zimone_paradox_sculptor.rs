pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        targets: TargetPlan::up_to(2, TargetRule::YOUR_CREATURE),
        program: &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::PlusOne,
            1,
        )],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(
                0,
                &[ChoiceColor::Blue, ChoiceColor::Green],
            ))
        },
        TargetPlan::up_to(2, TargetRule::your_permanent(CREATURE_KIND | ARTIFACT_KIND)),
        &[Instruction::DoubleCounters],
    )],
    ..CardRules::EMPTY
};
