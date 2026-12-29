pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule {
            kinds: CREATURE_KIND | ARTIFACT_KIND,
            ..DepartureRule::YOUR_OTHER_PERMANENT_DIES
        },
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Oil,
            1,
        )],
    )],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                remove: Some((Some(CounterKind::Oil), 4)),
                ..ActivationCost::mana_and_tap(ManaCost::with_symbols(2, &[ChoiceColor::Black]))
            },
            one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            &[Instruction::return_targets(ReturnSpec::OWNER)],
        )
    }],
    ..CardRules::EMPTY
};
