// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::tap(&[
            Instruction::AddMana(ManaProduction::colored(ChoiceColor::Red, 1)),
            Instruction::put_counters(Subject::Source, CounterKind::Stash, 1),
        ]),
        ActivatedAbility::untargeted(
            ActivationCost::TAP.with_self_sacrifice(),
            &[Instruction::AddMana(ManaProduction::ChoiceStat {
                colors: colors::ALL,
                amount: &StatValue::SourceCounters(CounterKind::Stash),
            })],
        ),
    ],
    ..CardRules::EMPTY
};
