pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::InstantSorcery,
            ordinal: None,
        },
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Charge,
            1,
        )],
    )],
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                remove: Some((Some(CounterKind::Charge), 2)),
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Blue]))
            },
            &[Instruction::draw(1)],
        ),
        ActivatedAbility::battlefield(
            ActivationCost {
                remove: Some((Some(CounterKind::Charge), 5)),
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red]))
            },
            one(TargetRule::Any),
            &[Instruction::damage(5)],
        ),
    ],
    ..CardRules::EMPTY
};
