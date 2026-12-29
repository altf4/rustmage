pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                tap: true,
                generic: 4,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::AttackingOrBlocking,
            }),
            program: &[Instruction::RemoveFromCombat(Subject::Targets)],
            sorcery: false,
            exhaust: false,
            once_per_turn: false,
            cycling: false,
        },
    ],
    ..CardRules::EMPTY
};
