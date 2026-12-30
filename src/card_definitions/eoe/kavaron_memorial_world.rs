pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_RED,
        ActivatedAbility::STATION,
        ActivatedAbility {
            guard: ActivationGuard::SourceCounterAtLeast {
                kind: CounterKind::Charge,
                minimum: 12,
            },
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    additional: Some(AdditionalCost::sacrifice(SacrificeFilter::LAND)),
                    ..ActivationCost::mana_and_tap(ManaCost::with_symbols(1, &[ChoiceColor::Red]))
                },
                &[
                    Instruction::create_tokens(Card(5309), 1),
                    Instruction::affect_group(
                        BattlefieldGroup::YOUR_CREATURES,
                        BattlefieldGroupEffect::Modify {
                            power: 1,
                            toughness: 0,
                            amount: AmountValue::Fixed(1),
                            keywords: Keywords::HASTE,
                        },
                    ),
                ],
            )
        },
    ],
    ..CardRules::EMPTY
};
