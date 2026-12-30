pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::ReturnDeath(
            ReturnDeathFilter::SourceWithoutCounter(CounterKind::MinusOne),
        )),
        &[Instruction::ReturnDeathCard(ReturnKind::Persist)],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(generic(2)),
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::Colors(colors::WHITE),
        }),
        &[Instruction::GrantUntilEndTurn { ability: 0 }],
    )],
    ..CardRules::EMPTY
};
