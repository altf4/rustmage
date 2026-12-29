const DOUBLE: ReplacementSpec = ReplacementSpec::DoubleTokens {
    effects_only: false,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, DOUBLE)],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::SacrificePermanents(2),
                filter: SacrificeFilter {
                    kinds: CREATURE_KIND | ARTIFACT_KIND,
                    ..SacrificeFilter::OTHER_CREATURE
                },
            }),
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::White; 2]))
        },
        &[
            Instruction::PhyrexianActivationCost(ChoiceColor::White),
            Instruction::PhyrexianActivationCost(ChoiceColor::White),
            Instruction::put_counters(Subject::Source, CounterKind::Indestructible, 1),
        ],
    )],
    ..CardRules::EMPTY
};
