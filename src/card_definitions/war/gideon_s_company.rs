pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LifeGained {
            first_only: false,
            own_turn: false,
        },
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            2,
        )],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::White])),
        one(TargetRule::Filtered {
            base: &TargetRule::PLANESWALKER,
            predicate: &TargetPredicate::Subtype("Gideon"),
        }),
        &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::Loyalty,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
