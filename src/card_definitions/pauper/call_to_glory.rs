pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::UntapPlayerCreatures(PlayerSet::Controller),
            Instruction::GrowCreatures {
                filter: CreatureFilter {
                    relation: 0,
                    other: false,
                    subtype: Some("Samurai"),
                    keyword: Keywords::NONE,
                    attacking: false,
                    tokens: None,
                    artifact: false,
                },
                power: 1,
                toughness: 1,
            },
        ],
    ),
    ..CardRules::EMPTY
};
