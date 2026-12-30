pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::DEFENDER,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            alternatives: &[
                ManaCost::with_symbols(6, &[ChoiceColor::Blue, ChoiceColor::Green]),
                ManaCost::with_symbols(6, &[ChoiceColor::Blue; 2]),
            ],
            ..ActivationCost::mana(ManaCost::with_symbols(6, &[ChoiceColor::Green; 2]))
        },
        &[Instruction::Adapt(3)],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttackWithoutDefenderWhen(
            StepGuard::at_least(StatValue::SourceCounters(CounterKind::PlusOne), 1),
        )],
    }],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(4, &[ChoiceColor::Blue, ChoiceColor::Green]),
            ManaCost::with_symbols(4, &[ChoiceColor::Blue; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
