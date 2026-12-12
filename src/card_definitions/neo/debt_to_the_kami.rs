pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Exile a creature",
            targets: one(TargetRule::Player {
                opponent_only: true,
            }),
            program: &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::ExileControlled,
                players: PlayerSet::Targeted,
                amount: 1,
                optional_skip: None,
                filter: SacrificeFilter {
                    kinds: 1,
                    other: false,
                    keywords: Keywords::NONE,
                    nonland: false,
                    source_only: false,
                    tokens: None,
                    subtype: None,
                    artifact_enchantment_or_token: false,
                },
            }],
        },
        SpellMode {
            text: "Exile a controlled enchantment",
            targets: one(TargetRule::Player {
                opponent_only: true,
            }),
            program: &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::ExileControlled,
                players: PlayerSet::Targeted,
                amount: 1,
                optional_skip: None,
                filter: SacrificeFilter {
                    kinds: 32,
                    other: false,
                    keywords: Keywords::NONE,
                    nonland: false,
                    source_only: false,
                    tokens: None,
                    subtype: None,
                    artifact_enchantment_or_token: false,
                },
            }],
        },
    ]),
    ..CardRules::EMPTY
};
