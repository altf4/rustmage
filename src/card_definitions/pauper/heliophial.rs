pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(generic(2)).with_self_sacrifice(),
        one(TargetRule::Any),
        &[Instruction::damage_amount(
            AmountValue::SourceCounterQuantity(CounterKind::Charge),
        )],
    )],
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::ColorsSpentKind(CounterKind::Charge),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
