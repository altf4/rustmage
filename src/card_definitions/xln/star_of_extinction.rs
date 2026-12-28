pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(2)),
        &[
            Instruction::Destroy,
            Instruction::DamageBattlefield {
                filters: &[BattlefieldFilter {
                    kinds: 1 | PLANESWALKER_KIND,
                    relation: -1,
                    nonland: false,
                    tapped: None,
                    without: Keywords::NONE,
                    subtype: None,
                    max_mana: u32::MAX,
                }],
                players: None,
                amount: 20,
            },
        ],
    ),
    ..CardRules::EMPTY
};
