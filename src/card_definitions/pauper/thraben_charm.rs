pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Thraben Charm deals damage equal to twice the number of creatures you control to target creature.",
            targets: one(TargetRule::Creature),
            program: &[Instruction::DamageScaled(AmountValue::Sum(&[
                AmountValue::Stat(StatValue::Count(CountFilter {
                    zone: CountZone::Battlefield,
                    relation: 0,
                    kind: 1,
                    exclude: 0,
                    subtype: None,
                    basic: false,
                    other: false,
                    cards_only: false,
                })),
                AmountValue::Stat(StatValue::Count(CountFilter {
                    zone: CountZone::Battlefield,
                    relation: 0,
                    kind: 1,
                    exclude: 0,
                    subtype: None,
                    basic: false,
                    other: false,
                    cards_only: false,
                })),
            ]))],
        },
        SpellMode {
            text: "Destroy target enchantment.",
            targets: one(object(32)),
            program: &[Instruction::Destroy],
        },
        SpellMode {
            text: "Exile any number of target players' graveyards.",
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Player {
                    opponent_only: false,
                },
                min: 0,
                max: usize::MAX,
            }),
            program: &[Instruction::ExileGraveyard(PlayerSet::Targeted)],
        },
    ]),
    ..CardRules::EMPTY
};
