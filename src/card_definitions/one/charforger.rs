pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(Card(5343), 1)]),
        TriggeredAbility::on_departure(
            DepartureRule {
                kinds: CREATURE_KIND | ARTIFACT_KIND,
                ..DepartureRule::YOUR_OTHER_PERMANENT_DIES
            },
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::Oil,
                1,
            )],
        ),
    ],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            remove: Some((Some(CounterKind::Oil), 3)),
            ..ActivationCost::ZERO
        },
        &[Instruction::exile_and_play_this_turn(1)],
    )],
    ..CardRules::EMPTY
};
