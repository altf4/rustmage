// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::REACH,
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::Union(&[
            TargetRule::Player {
                opponent_only: false,
            },
            TargetRule::Filtered {
                base: &object(0),
                predicate: &TargetPredicate::Kinds(256),
            },
        ])),
        program: &[Instruction::Damage(2)],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
