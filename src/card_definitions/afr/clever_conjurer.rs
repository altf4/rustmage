const ANY_PERMANENT: TargetRule = TargetRule::PERMANENT;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        sorcery: true,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        targets: one(TargetRule::Filtered {
            base: &ANY_PERMANENT,
            predicate: &TargetPredicate::WithoutName("Clever Conjurer"),
        }),
        program: &[Instruction::Untap(Subject::Targets)],
    }],
    ..CardRules::EMPTY
};
