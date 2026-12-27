pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Deal 1 damage to each creature without flying.",
            targets: TargetPlan::NONE,
            program: &[Instruction::DamageBattlefield {
                filters: &[BattlefieldFilter {
                    kinds: 1,
                    relation: -1,
                    nonland: false,
                    tapped: None,
                    without: Keywords::FLYING,
                    subtype: None,
                    max_mana: u32::MAX,
                }],
                players: None,
                amount: 1,
            }],
        },
        SpellMode {
            text: "Deal 1 damage to each creature with flying.",
            targets: TargetPlan::NONE,
            program: &[Instruction::DamageCreaturesWithKeyword {
                keyword: Keywords::FLYING,
                amount: AmountValue::Fixed(1),
            }],
        },
    ]),
    ..CardRules::EMPTY
};
