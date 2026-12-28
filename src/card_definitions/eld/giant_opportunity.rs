pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::SacrificeAsCost,
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    kinds: 0,
                    keywords: Keywords::NONE,
                    source_only: false,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: Some("Food"),
                },
                amount: 2,
                optional_skip: Some(2),
            },
            Instruction::create_tokens(Card::from_catalogue_id(10644), 1),
            Instruction::Skip(1),
            Instruction::create_tokens(Card::from_catalogue_id(5246), 3),
        ],
    ),
    ..CardRules::EMPTY
};
