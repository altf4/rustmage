pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InstantSorceryCastOrCopied(CastRelation::You),
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Book,
            1,
        )],
    )],
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                remove: Some((Some(CounterKind::Book), 1)),
                ..ActivationCost::TAP
            },
            &[Instruction::AddMana(ManaProduction::colorless(1))],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                remove: Some((Some(CounterKind::Book), 3)),
                ..ActivationCost::mana_and_tap(generic(3))
            },
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
