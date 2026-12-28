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
            base: &TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 0,
                relation: 0,
                other: false,
                tapped: false,
                nonland: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            predicate: &TargetPredicate::Subtype("Phoenix"),
        }),
        program: &[Instruction::ReturnTargets(ReturnSpec::OWNER.tapped())],
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
    }],
    deck_limit: None,
    ..CardRules::EMPTY
};
