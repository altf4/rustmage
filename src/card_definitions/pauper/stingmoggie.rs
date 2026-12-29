pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    enters: Counters {
        plus_one: 2,
        ..CardRules::EMPTY.enters
    },
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            remove: Some((Some(CounterKind::PlusOne), 1)),
            ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Red]))
        },
        one(object(LAND_KIND | ARTIFACT_KIND)),
        &[Instruction::DESTROY],
    )],
    ..CardRules::EMPTY
};
