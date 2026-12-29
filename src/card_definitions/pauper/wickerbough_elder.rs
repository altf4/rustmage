pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    enters: Counters {
        minus_one: 1,
        ..CardRules::EMPTY.enters
    },
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            remove: Some((Some(CounterKind::MinusOne), 1)),
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Green]))
        },
        one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
        &[Instruction::DESTROY],
    )],
    ..CardRules::EMPTY
};
