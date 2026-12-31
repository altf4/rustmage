pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(1)),
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::Storage,
                1,
            )],
        ),
        ActivatedAbility::tap(&[
            Instruction::SourceCounterCost {
                kind: CounterKind::Storage,
            },
            Instruction::AddManaScaled {
                players: PlayerSet::Controller,
                unit: ManaUnit::Combination,
                amount: AmountValue::PaidSourceCounterQuantity(CounterKind::Storage),
                quality: &ManaQuality::restricted(ManaRestriction::SubtypeSpellOrActivation(
                    "Dragon",
                )),
            },
        ]),
    ],
    ..CardRules::EMPTY
};
