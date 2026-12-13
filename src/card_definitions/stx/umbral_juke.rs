pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Require a sacrifice",
            targets: one(TargetRule::Player {
                opponent_only: false,
            }),
            program: &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::Sacrifice,
                players: PlayerSet::Targeted,
                filter: SacrificeFilter {
                    kinds: 65,
                    keywords: Keywords::NONE,
                    source_only: false,
                    nonland: false,
                    other: false,
                    tokens: None,
                    subtype: None,
                    artifact_enchantment_or_token: false,
                },
                amount: 1,
                optional_skip: None,
            }],
        },
        SpellMode {
            text: "Create an Inkling",
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                token: Card::from_catalogue_id(8984),
                amount: 1,
                tapped: false,
            }],
        },
    ]),
    ..CardRules::EMPTY
};
