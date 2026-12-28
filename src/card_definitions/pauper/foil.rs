pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Spell), &[Instruction::Counter]),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfAlternativeWithPayment {
            mana: ManaCost::ZERO,
            guard: &StepGuard::Always,
            payment: &AdditionalCost {
                kind: EffectChoiceKind::DiscardTwoIncludingSubtype("Island"),
                filter: SacrificeFilter::ANY,
            },
        }],
    }],
    ..CardRules::EMPTY
};
