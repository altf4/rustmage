pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::GainLife(PlayerSet::Controller, 2),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::Discard,
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    kinds: 0,
                    keywords: Keywords::NONE,
                    other: false,
                    source_only: false,
                    nonland: false,
                    tokens: None,
                    subtype: None,
                    artifact_enchantment_or_token: false,
                },
                amount: 2,
                optional_skip: Some(1),
            },
            Instruction::Draw(PlayerSet::Controller, 3),
        ],
    ),
    ..CardRules::EMPTY
};
