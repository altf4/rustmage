pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::WithoutColors(4),
        }),
        &[Instruction::DESTROY_WITHOUT_REGENERATION],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfAlternativeWithPayment {
            mana: ManaCost::ZERO,
            guard: &StepGuard::ControlsPermanentSubtypeAny(&["Swamp"]),
            payment: &AdditionalCost {
                kind: EffectChoiceKind::PayLife(4),
                filter: SacrificeFilter::ANY,
            },
        }],
    }],
    ..CardRules::EMPTY
};
