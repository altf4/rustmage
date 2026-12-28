pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Any), &[Instruction::Damage(4)]),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfAlternativeWithPayment {
            mana: ManaCost::ZERO,
            guard: &StepGuard::Always,
            payment: &AdditionalCost {
                kind: EffectChoiceKind::SacrificePermanents(2),
                filter: SacrificeFilter {
                    subtype: Some("Mountain"),
                    ..SacrificeFilter::LAND
                },
            },
        }],
    }],
    ..CardRules::EMPTY
};
