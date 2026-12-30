pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::LIFELINK,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::FilteredCost {
                    action: CostAction::Sacrifice,
                    any: &[
                        CostMatch::OtherKinds(CREATURE_KIND),
                        CostMatch::Kinds(ARTIFACT_KIND),
                    ],
                },
                filter: SacrificeFilter::ARTIFACT_OR_CREATURE,
            }),
            ..ActivationCost::mana(generic(1))
        },
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
