// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 2,
            colored: [0, 0, 0, 0, 0, 0],
            mana_component: true,

            additional: Some(AdditionalCost::DISCARD),
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::CREATURE),
        program: &[
            Instruction::put_counters(Subject::Targets, CounterKind::MinusOne, 1),
            Instruction::prevent_blocking(Subject::Targets),
        ],
        cycling: false,
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
