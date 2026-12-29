const TAP: ActivationCost = ActivationCost::TAP;
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[
        ActivatedAbility::untargeted(
            TAP,
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::Oil,
                1,
            )],
        ),
        ActivatedAbility::battlefield(
            ActivationCost {
                remove: Some((Some(CounterKind::Oil), 1)),
                ..TAP
            },
            one(TargetRule::LAND),
            &[Instruction::Untap(Subject::Targets)],
        ),
    ],
    ..CardRules::EMPTY
};
