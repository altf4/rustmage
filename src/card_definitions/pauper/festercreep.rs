pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    enters: Counters {
        plus_one: 1,
        ..CardRules::EMPTY.enters
    },
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            remove: Some((Some(CounterKind::PlusOne), 1)),
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
        },
        &[Instruction::grow_group(
            BattlefieldGroup::OTHER_CREATURES,
            -1,
            -1,
        )],
    )],
    ..CardRules::EMPTY
};
