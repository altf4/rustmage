pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    entry: EntryTapped::Always,
    activated: &[ActivatedAbility::tap_for_colors::<17>()],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfAlternativeWithPayment {
            mana: ManaCost {
                generic: 1,
                colored: [0, 0, 0, 0, 0, 0],
            },
            guard: &StepGuard::Always,
            payment: &AdditionalCost {
                kind: EffectChoiceKind::ReturnBasicLands(1),
                filter: SacrificeFilter::LAND,
            },
        }],
    }],
    ..CardRules::EMPTY
};
