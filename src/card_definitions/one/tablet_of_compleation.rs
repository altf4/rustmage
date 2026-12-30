const TAP: ActivatedAbility = ActivatedAbility::tap(&[Instruction::put_counters(
    Subject::Source,
    CounterKind::Oil,
    1,
)]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        TAP,
        ActivatedAbility {
            guard: ActivationGuard::SourceCounterAtLeast {
                kind: CounterKind::Oil,
                minimum: 2,
            },
            ..ActivatedAbility::TAP_COLORLESS
        },
        ActivatedAbility {
            guard: ActivationGuard::SourceCounterAtLeast {
                kind: CounterKind::Oil,
                minimum: 5,
            },
            ..ActivatedAbility::untargeted(
                ActivationCost::mana_and_tap(generic(1)),
                &[Instruction::draw(1)],
            )
        },
    ],
    ..CardRules::EMPTY
};
