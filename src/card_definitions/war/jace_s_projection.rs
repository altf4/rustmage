pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CardDrawn {
            relation: CastRelation::You,
            ordinal: None,
        },
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            1,
        )],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Blue])),
        one(TargetRule::Filtered {
            base: &TargetRule::PLANESWALKER,
            predicate: &TargetPredicate::Subtype("Jace"),
        }),
        &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::Loyalty,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
