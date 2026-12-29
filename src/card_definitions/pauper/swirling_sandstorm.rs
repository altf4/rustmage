pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::Count(CountFilter {
                        zone: CountZone::Graveyard,
                        relation: 0,
                        kind: 0,
                        exclude: 0,
                        subtype: None,
                        basic: false,
                        other: false,
                        cards_only: true,
                    }),
                    minimum: Some(7),
                    maximum: None,
                },
                skip: 1,
            },
            Instruction::damage_group(
                BattlefieldGroup::Matching(&[BattlefieldFilter {
                    without: Keywords::FLYING,
                    ..BattlefieldFilter::CREATURE
                }]),
                AmountValue::Fixed(5),
            ),
        ],
    ),
    ..CardRules::EMPTY
};
