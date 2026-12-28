pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(2)),
        &[
            Instruction::Destroy,
            Instruction::DamageBattlefield {
                filters: &[BattlefieldFilter {
                    kinds: 1,
                    relation: -1,
                    nonland: false,
                    tapped: None,
                    without: Keywords::NONE,
                    subtype: Some("Human"),
                    max_mana: u32::MAX,
                }],
                players: None,
                amount: 1,
            },
        ],
    ),
    ..CardRules::EMPTY
};
