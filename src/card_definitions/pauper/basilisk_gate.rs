pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                generic: 2,
                mana_component: true,
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::Grow {
                subject: Subject::Targets,
                amount: AmountValue::Stat(StatValue::Count(CountFilter {
                    subtype: Some("Gate"),
                    ..CountFilter::controlled(LAND_KIND)
                })),
                power: 1,
                toughness: 1,
            }],
            sorcery: true,
            once_per_turn: false,
            exhaust: false,
            cycling: false,
        },
    ],
    ..CardRules::EMPTY
};
