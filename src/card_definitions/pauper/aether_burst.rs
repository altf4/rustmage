pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Creature,
            min: 0,
            max: usize::MAX,
        }),
        &[
            Instruction::UpToTargets(AmountValue::Sum(&[
                AmountValue::Fixed(1),
                AmountValue::Stat(StatValue::NamedCount {
                    filter: CountFilter {
                        zone: CountZone::Graveyard,
                        relation: -1,
                        kind: 0,
                        exclude: 0,
                        subtype: None,
                        basic: false,
                        other: false,
                        cards_only: true,
                    },
                    name: "Aether Burst",
                }),
            ])),
            Instruction::ReturnToHand,
        ],
    ),
    ..CardRules::EMPTY
};
