pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::DEFENDER,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttackWithoutDefenderWhen(
            StepGuard::at_least(StatValue::InstantSorcerySpellsCastThisTurn, 1),
        )],
    }],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost {
                colored: [0, 2, 0, 0, 0, 0],
                generic: 1,
            },
            ManaCost {
                colored: [0, 1, 0, 1, 0, 0],
                generic: 1,
            },
            ManaCost {
                colored: [0, 0, 0, 2, 0, 0],
                generic: 1,
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
