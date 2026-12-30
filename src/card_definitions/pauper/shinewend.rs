pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::FLYING,
    enters: Counters {
        plus_one: 1,
        ..CardRules::EMPTY.enters
    },
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            remove: Some((Some(CounterKind::PlusOne), 1)),
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::White]))
        },
        one(TargetRule::ENCHANTMENT),
        &[Instruction::DESTROY],
    )],
    ..CardRules::EMPTY
};
