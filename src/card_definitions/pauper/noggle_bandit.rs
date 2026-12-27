pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ForbiddenBlocker(&[
            TargetPredicate::WithoutKeyword(Keywords::DEFENDER),
        ])],
    }],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost {
                generic: 1,
                colored: [0, 1, 0, 1, 0, 0],
            },
            ManaCost {
                generic: 1,
                colored: [0, 0, 0, 2, 0, 0],
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
