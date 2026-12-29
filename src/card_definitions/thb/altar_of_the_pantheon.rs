pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::DevotionIncrease(1)],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::AddMana(ManaProduction::any_color(1)),
            Instruction::GainLifeIfControlsAny {
                amount: 1,
                filters: &[
                    ControlledPermanentFilter {
                        subtype: Some("God"),
                        ..ControlledPermanentFilter::ANY
                    },
                    ControlledPermanentFilter {
                        subtype: Some("Demigod"),
                        ..ControlledPermanentFilter::ANY
                    },
                    ControlledPermanentFilter {
                        legendary: true,
                        all_kinds: ENCHANTMENT_KIND,
                        ..ControlledPermanentFilter::ANY
                    },
                ],
            },
        ],
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
    }],
    ..CardRules::EMPTY
};
