const OTHER_GRAVE: TargetRule = TargetRule::Object(ObjectTarget {
    other: true,
    ..ObjectTarget::YOUR_GRAVEYARD
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(2, 2)],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            exile_self: true,
            generic: 1,
            colored: [1, 0, 0, 0, 0, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::Union(&[
            TargetRule::Filtered {
                base: &OTHER_GRAVE,
                predicate: &TargetPredicate::Subtype("Aura"),
            },
            TargetRule::Filtered {
                base: &OTHER_GRAVE,
                predicate: &TargetPredicate::Subtype("Equipment"),
            },
        ])),
        program: &[Instruction::RETURN_TO_HAND],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
