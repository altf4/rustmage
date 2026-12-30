pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::grow_group(
            BattlefieldGroup::YOUR_CREATURES,
            1,
            1,
        )],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfAlternativeWithPayment {
            mana: ManaCost::ZERO,
            guard: &StepGuard::ControlsPermanentSubtypeAny(&["Plains"]),
            payment: &AdditionalCost {
                kind: EffectChoiceKind::TapPermanents(1),
                filter: SacrificeFilter::CREATURE,
            },
        }],
    }],
    ..CardRules::EMPTY
};
