pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Exile target Zombie.",
            targets: one(TargetRule::Filtered {
                base: &object(0),
                predicate: &TargetPredicate::Subtype("Zombie"),
            }),
            program: &[Instruction::Exile],
        },
        SpellMode {
            text: "Target opponent exiles two cards from their hand.",
            targets: one(TargetRule::Player {
                opponent_only: true,
            }),
            program: &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::ExileFromHand,
                players: PlayerSet::Targeted,
                filter: SacrificeFilter {
                    keywords: Keywords::NONE,
                    source_only: false,
                    kinds: 0,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
                amount: 2,
                optional_skip: None,
            }],
        },
    ]),
    ..CardRules::EMPTY
};
