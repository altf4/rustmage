const BEAR: Card = Card::from_catalogue_id(5414);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokens {
                players: PlayerSet::ControllingAnyKind(16 | 32),
                token: BEAR,
                amount: AmountValue::Fixed(1),
                tapped: false,
            },
            Instruction::MoveBattlefield {
                filters: &[BattlefieldFilter {
                    kinds: 16 | 32,
                    relation: -1,
                    nonland: false,
                    tapped: None,
                    without: Keywords::NONE,
                    subtype: None,
                    max_mana: u32::MAX,
                }],
                exile: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};
