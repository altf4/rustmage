const CREATURE_OR_WALKER: u8 = 1 | 64;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::RememberAnyPermanents,
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    kinds: CREATURE_OR_WALKER,
                    nonland: false,
                    other: false,
                    source_only: false,
                    subtype: None,
                    tokens: None,
                    keywords: Keywords::NONE,
                    artifact_enchantment_or_token: false,
                },
                amount: 1,
                optional_skip: None,
            },
            Instruction::DestroyKindsExceptRemembered(CREATURE_OR_WALKER as u16),
        ],
    ),
    ..CardRules::EMPTY
};
