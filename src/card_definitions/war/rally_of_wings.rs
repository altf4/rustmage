pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::UntapPlayerCreatures(PlayerSet::Controller),
            Instruction::GrowCreatures {
                filter: CreatureFilter {
                    relation: 0,
                    other: false,
                    subtype: None,
                    keyword: Keywords::FLYING,
                    attacking: false,
                    tokens: None,
                    artifact: false,
                },
                power: 2,
                toughness: 2,
            },
        ],
    ),
    ..CardRules::EMPTY
};
