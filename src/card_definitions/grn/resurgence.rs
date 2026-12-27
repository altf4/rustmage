pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::GrantCreatures {
                filter: CreatureFilter {
                    relation: 0,
                    other: false,
                    subtype: None,
                    keyword: Keywords::NONE,
                    attacking: false,
                    tokens: None,
                    artifact: false,
                },
                keywords: Keywords::FIRST_STRIKE.union(Keywords::VIGILANCE),
            },
            Instruction::CombatAndMainAfterCurrentMain(1),
        ],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(11481)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
