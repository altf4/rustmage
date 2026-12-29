pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokensEnteringWithCounters {
                token: Card::from_catalogue_id(6068),
                amount: 1,
                kind: CounterKind::PlusOne,
                counters: AmountValue::Fixed(3),
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                subtypes: &["Phyrexian"],
                relation: CastRelation::You,
                ..DepartureRule::DIES
            }),
            targets: TargetPlan::NONE,
            program: &[Instruction::surveil(1)],
        },
    ],
    ..CardRules::EMPTY
};
