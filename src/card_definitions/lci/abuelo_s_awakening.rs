pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::in_your_graveyard(ARTIFACT_KIND),
            TargetRule::Filtered {
                base: &TargetRule::in_your_graveyard(ENCHANTMENT_KIND),
                predicate: &TargetPredicate::WithoutSubtype("Aura"),
            },
        ])),
        &[Instruction::ReturnGraveyardTargetsAnimated {
            animation: &AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Additional(&["Spirit"]),
                base: Some((1, 1)),
                keywords: Keywords::FLYING,
                duration: AnimationDuration::Permanent,
            },
            x_counters: Some(CounterKind::PlusOne),
        }],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
