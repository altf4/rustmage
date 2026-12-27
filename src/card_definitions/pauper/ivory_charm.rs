pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "All creatures get -2/-0 until end of turn.",
            targets: TargetPlan::NONE,
            program: &[Instruction::GrowCreatures {
                filter: CreatureFilter {
                    relation: -1,
                    other: false,
                    subtype: None,
                    keyword: Keywords::NONE,
                    attacking: false,
                    tokens: None,
                    artifact: false,
                },
                power: -2,
                toughness: 0,
            }],
        },
        SpellMode {
            text: "Tap target creature.",
            targets: one(TargetRule::Creature),
            program: &[Instruction::Tap],
        },
        SpellMode {
            text: "Prevent the next 1 damage that would be dealt to any target this turn.",
            targets: one(TargetRule::Any),
            program: &[Instruction::PreventNextDamageToTarget {
                amount: AmountValue::Fixed(1),
            }],
        },
    ]),
    ..CardRules::EMPTY
};
