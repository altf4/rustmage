pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::YOUR_END_STEP,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::create_tokens(Card::from_catalogue_id(7804), 1),
                Instruction::If {
                    guard: StepGuard::Expression {
                        value: StatValue::Count(CountFilter::controlled(0)),
                        minimum: Some(13),
                        maximum: Some(13),
                    },
                    skip: 2,
                },
                Instruction::may_sacrifice(SacrificeFilter::SOURCE, 1),
                Instruction::Reflexive { ability: 1 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::Any),
            program: &[Instruction::damage(7)],
        },
    ],
    ..CardRules::EMPTY
};
