pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, 2, 0)],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfAlternativeWithPayment {
            mana: ManaCost::ZERO,
            guard: &StepGuard::ControlsPermanentSubtypeAny(&["Swamp"]),
            payment: &AdditionalCost {
                kind: EffectChoiceKind::PayLife(2),
                filter: SacrificeFilter::ANY,
            },
        }],
    }],
    ..CardRules::EMPTY
};
