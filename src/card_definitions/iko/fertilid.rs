pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    enters: Counters {
        plus_one: 2,
        ..CardRules::EMPTY.enters
    },
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            remove: Some((Some(CounterKind::PlusOne), 1)),
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Green]))
        },
        one(TargetRule::PLAYER),
        &[Instruction::SearchFor {
            player: PlayerSet::Targeted,
            required: false,
            spec: SearchSpec::to_battlefield(SearchFilter::BasicLand, 1, true),
        }],
    )],
    ..CardRules::EMPTY
};
