pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule::YOUR_CREATURE_DIES),
        &[
            Instruction::scry(1),
            Instruction::put_counters(Subject::Source, CounterKind::Oil, 1),
        ],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            remove: Some((Some(CounterKind::Oil), 2)),
            ..ActivationCost::mana_and_tap(generic(1))
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
