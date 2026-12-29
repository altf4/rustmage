// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, object(PLANESWALKER_KIND)),
        &[
            Instruction::DestroyCounted {
                kinds: PLANESWALKER_KIND,
            },
            Instruction::ChooseControlledPermanentForCounters {
                filter: SacrificeFilter {
                    kinds: PLANESWALKER_KIND as u8,
                    ..SacrificeFilter::ANY
                },
                kind: CounterKind::Loyalty,
                amount: AmountValue::Multiple {
                    value: &AmountValue::MovedCount,
                    factor: 2,
                },
            },
        ],
    ),
    ..CardRules::EMPTY
};
