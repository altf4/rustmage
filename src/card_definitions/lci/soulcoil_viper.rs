pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Black]))
            },
            one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            &[Instruction::return_targets(
                ReturnSpec::YOUR_CONTROL.with_counter(CounterKind::Finality, 1),
            )],
        )
    }],
    ..CardRules::EMPTY
};
