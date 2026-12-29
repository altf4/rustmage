pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::up_to(1, TargetRule::in_your_graveyard(ARTIFACT_KIND)),
            TargetSpec::up_to(1, TargetRule::in_your_graveyard(LAND_KIND)),
            TargetSpec::up_to(
                1,
                TargetRule::Filtered {
                    base: &TargetRule::in_your_graveyard(ENCHANTMENT_KIND),
                    predicate: &TargetPredicate::WithoutSubtype("Aura"),
                },
            ),
        ]),
        &[Instruction::ReturnGraveyardTargetsAnimated {
            animation: &AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
                base: Some((5, 5)),
                keywords: Keywords::NONE,
                duration: AnimationDuration::Permanent,
            },
            x_counters: None,
        }],
    ),
    ..CardRules::EMPTY
};
