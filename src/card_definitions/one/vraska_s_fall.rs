pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::Sacrifice,
                players: PlayerSet::Opponent,
                filter: SacrificeFilter {
                    kinds: 1 | 64,
                    nonland: false,
                    other: false,
                    keywords: Keywords::NONE,
                    source_only: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
                amount: 1,
                optional_skip: None,
            },
            Instruction::AddPoison(PlayerSet::Opponent, 1),
        ],
    ),
    ..CardRules::EMPTY
};
