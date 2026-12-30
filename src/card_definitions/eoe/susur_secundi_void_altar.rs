pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_BLACK,
        ActivatedAbility::STATION,
        ActivatedAbility {
            guard: ActivationGuard::SourceCounterAtLeast {
                kind: CounterKind::Charge,
                minimum: 12,
            },
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    additional: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
                    life: 2,
                    ..ActivationCost::mana_and_tap(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
                },
                &[Instruction::Draw(
                    PlayerSet::Controller,
                    AmountValue::SacrificeCostPower,
                )],
            )
        },
    ],
    ..CardRules::EMPTY
};
