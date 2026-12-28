pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(object(65)), &[Instruction::Damage(5)]),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfAlternativeWithPayment {
            mana: ManaCost::ZERO,
            guard: &StepGuard::YourTurn,
            payment: &AdditionalCost::sacrifice(SacrificeFilter {
                subtype: Some("Mountain"),
                ..SacrificeFilter::LAND
            }),
        }],
    }],
    ..CardRules::EMPTY
};
