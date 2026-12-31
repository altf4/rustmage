const RENOWN: TriggeredAbility = TriggeredAbility::untargeted(
    TriggerCondition::RENOWN,
    &[
        Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
        Instruction::BecomeRenowned,
    ],
);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[RENOWN],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White; 2])),
        one(TargetRule::CREATURE),
        &[Instruction::Tap(Subject::Targets)],
    )],
    ..CardRules::EMPTY
};
