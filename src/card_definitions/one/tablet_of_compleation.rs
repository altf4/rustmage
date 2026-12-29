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
            program: &[Instruction::AddMana(ManaProduction::colorless(1))],
            ..TAP
        },
        ActivatedAbility {
            guard: ActivationGuard::SourceCounterAtLeast {
                kind: CounterKind::Oil,
                minimum: 5,
            },
            cost: ActivationCost {
                generic: 1,
                mana_component: true,
                ..TAP.cost
            },
            program: &[Instruction::draw(1)],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
