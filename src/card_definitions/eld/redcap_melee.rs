pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1 | 64)),
        &[
            Instruction::DamageRememberPermanents(4),
            Instruction::IfDealtDamageToPermanentWithoutColor {
                color: ChoiceColor::Red,
                skip: 1,
            },
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::Sacrifice,
                players: PlayerSet::Controller,
                amount: 1,
                optional_skip: None,
                filter: SacrificeFilter {
                    kinds: 2,
                    keywords: Keywords::NONE,
                    nonland: false,
                    source_only: false,
                    other: false,
                    subtype: None,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                },
            },
        ],
    ),
    ..CardRules::EMPTY
};
