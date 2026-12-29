pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::Grow {
            subject: Subject::Targets,
            power: 1,
            toughness: 0,
            amount: AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Mountain"),
                ..CountFilter::controlled(0)
            })),
        }],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfAlternativeWithPayment {
            mana: ManaCost::ZERO,
            guard: &StepGuard::Always,
            payment: &AdditionalCost::sacrifice(SacrificeFilter {
                subtype: Some("Mountain"),
                ..SacrificeFilter::LAND
            }),
        }],
    }],
    ..CardRules::EMPTY
};
