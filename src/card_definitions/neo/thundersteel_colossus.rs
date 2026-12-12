pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::TRAMPLE.union(Keywords::HASTE),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: false,
        cost: ActivationCost::ZERO,
        targets: TargetPlan::NONE,
        program: &[Instruction::Crew { minimum: 2 }],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 20,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::IntrinsicKeywords(
            Keywords::TRAMPLE.union(Keywords::HASTE),
        )],
    }],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 7,
            toughness: 7,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
