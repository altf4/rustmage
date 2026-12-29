const fn optional(rule: TargetRule) -> TargetSpec {
    TargetSpec {
        rule,
        min: 0,
        max: 1,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            optional(TargetRule::in_your_graveyard(16)),
            optional(TargetRule::in_your_graveyard(2)),
            optional(TargetRule::Filtered {
                base: &TargetRule::in_your_graveyard(32),
                predicate: &TargetPredicate::WithoutSubtype("Aura"),
            }),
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
