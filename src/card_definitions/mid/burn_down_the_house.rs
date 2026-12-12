pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Deal 5 damage to each creature and each planeswalker.",
            targets: TargetPlan::NONE,
            program: &[Instruction::DamageBattlefield {
                filters: &[BattlefieldFilter {
                    kinds: 65,
                    relation: -1,
                    nonland: false,
                    tapped: None,
                    without: Keywords::NONE,
                    subtype: None,
                    max_mana: u32::MAX,
                }],
                players: None,
                amount: 5,
            }],
        },
        SpellMode {
            text: "Create three Devils that gain haste until end of turn.",
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokensWithTemporaryKeywords {
                token: Card(7236),
                amount: AmountValue::Fixed(3),
                keywords: Keywords::HASTE,
            }],
        },
    ]),
    ..CardRules::EMPTY
};
