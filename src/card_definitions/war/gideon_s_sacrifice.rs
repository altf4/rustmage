pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::RememberPermanents {
                    require_battlefield_source: false,
                },
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    source_only: false,
                    kinds: 1 | 64,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                    keywords: Keywords::NONE,
                },
                amount: 1,
                optional_skip: None,
            },
            Instruction::RedirectPlayerAndControlledPermanentDamageToRememberedThisTurn,
        ],
    ),
    ..CardRules::EMPTY
};
