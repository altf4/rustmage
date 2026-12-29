const TWICE: ReplacementSpec = ReplacementSpec::Proliferate {
    relation: CastRelation::You,
    factor: 2,
    add: 0,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, TWICE)],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::RemoveOtherPermanentCounters {
                    amount: printed_nonzero!(3),
                    bearer_kinds: CREATURE_KIND | ARTIFACT_KIND | PLANESWALKER_KIND,
                },
                filter: SacrificeFilter {
                    kinds: CREATURE_KIND | ARTIFACT_KIND | PLANESWALKER_KIND,
                    ..SacrificeFilter::OTHER_CREATURE
                },
            }),
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Blue; 2]))
        },
        &[
            Instruction::PhyrexianActivationCost(ChoiceColor::Blue),
            Instruction::PhyrexianActivationCost(ChoiceColor::Blue),
            Instruction::put_counters(Subject::Source, CounterKind::Indestructible, 1),
        ],
    )],
    ..CardRules::EMPTY
};
