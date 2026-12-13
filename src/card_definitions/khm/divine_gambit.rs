pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1 | 16 | 32,
            relation: 1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[
            Instruction::Exile,
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::HandPermanent {
                    maximum: u64::MAX,
                    tapped: false,
                },
                players: PlayerSet::TargetController,
                filter: SacrificeFilter {
                    kinds: 0,
                    source_only: false,
                    other: false,
                    nonland: false,
                    tokens: None,
                    keywords: Keywords::NONE,
                    subtype: None,
                    artifact_enchantment_or_token: false,
                },
                amount: 1,
                optional_skip: Some(0),
            },
        ],
    ),
    ..CardRules::EMPTY
};
