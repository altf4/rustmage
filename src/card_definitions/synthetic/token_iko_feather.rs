pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::Filtered {
            base: &TargetRule::in_your_graveyard(0),
            predicate: &TargetPredicate::Subtype("Phoenix"),
        }),
        program: &[Instruction::return_targets(ReturnSpec::OWNER.tapped())],
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
    }],
    deck_limit: None,
    ..CardRules::EMPTY
};
