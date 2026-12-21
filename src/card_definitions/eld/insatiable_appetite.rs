pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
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
                amount: 1,
                optional_skip: Some(2),
            },
            Instruction::Grow {
                subject: Subject::Targets,
                power: 5,
                toughness: 5,
            },
            Instruction::Skip(1),
            Instruction::Grow {
                subject: Subject::Targets,
                power: 3,
                toughness: 3,
            },
        ],
    ),
    ..CardRules::EMPTY
};
