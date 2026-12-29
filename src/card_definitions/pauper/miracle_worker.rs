pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Filtered {
                base: &TargetRule::PERMANENT,
                predicate: &TargetPredicate::Subtype("Aura"),
            },
            predicate: &TargetPredicate::AuraOrEquipmentAttachedToControlledCreature,
        }),
        program: &[Instruction::DESTROY],
        once_per_turn: false,
        sorcery: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
