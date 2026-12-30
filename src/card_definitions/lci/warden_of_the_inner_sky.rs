const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::KeywordGrant(
        KeywordGrant::source(Keywords::FLYING.union(Keywords::VIGILANCE)).when(
            StatValue::AtLeast {
                value: &StatValue::SourceTotalCounters,
                minimum: 3,
            },
        ),
    )],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    static_groups: GROUPS,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::TapPermanents(3),
                    filter: SacrificeFilter::ARTIFACT_OR_CREATURE,
                }),
                ..ActivationCost::ZERO
            },
            &[
                Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
                Instruction::scry(1),
            ],
        )
    }],
    ..CardRules::EMPTY
};
