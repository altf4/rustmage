pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ReturnToHand,
                filter: SacrificeFilter {
                    source_only: true,
                    ..SacrificeFilter::ANY
                },
            }),
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::UnblockedAttacker,
        }),
        program: &[Instruction::PreventDamageFromTargetsThisTurn { combat_only: true }],
        sorcery: false,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
