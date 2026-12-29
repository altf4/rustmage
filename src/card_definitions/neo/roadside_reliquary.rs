pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
            sorcery: false,
            cost: ActivationCost {
                generic: 2,
                mana_component: true,
                tap: true,
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::IfResolvedStatAtLeast {
                    value: ResolvedStatValue::Stat(StatValue::Count(CountFilter::controlled(
                        ARTIFACT_KIND,
                    ))),
                    minimum: 1,
                    skip: 1,
                },
                Instruction::draw(1),
                Instruction::IfResolvedStatAtLeast {
                    value: ResolvedStatValue::Stat(StatValue::Count(CountFilter::controlled(
                        ENCHANTMENT_KIND,
                    ))),
                    minimum: 1,
                    skip: 1,
                },
                Instruction::draw(1),
            ],
        },
    ],
    ..CardRules::EMPTY
};
