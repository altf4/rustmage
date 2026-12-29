pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Thraben Charm deals damage equal to twice the number of creatures you control to target creature.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::Damage(AmountValue::Sum(&[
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
            targets: TargetPlan::up_to(usize::MAX, TargetRule::PLAYER),
            program: &[Instruction::ExileGraveyard(PlayerSet::Targeted)],
        },
    ]),
    ..CardRules::EMPTY
};
