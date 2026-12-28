pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: false,
        }),
        &[
            Instruction::Discard(PlayerSet::Targeted, AmountValue::Fixed(2)),
            Instruction::GrantPermanentGroupKeywords {
                filters: &[
                    BattlefieldFilter {
                        kinds: 0,
                        relation: 0,
                        nonland: false,
                        tapped: None,
                        without: Keywords::NONE,
                        subtype: Some("Ninja"),
                        max_mana: u32::MAX,
                    },
                    BattlefieldFilter {
                        kinds: 0,
                        relation: 0,
                        nonland: false,
                        tapped: None,
                        without: Keywords::NONE,
                        subtype: Some("Rogue"),
                        max_mana: u32::MAX,
                    },
                ],
                keywords: Keywords::MENACE,
            },
        ],
    ),
    ..CardRules::EMPTY
};
