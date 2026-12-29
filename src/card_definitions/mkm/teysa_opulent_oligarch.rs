pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::End,
                relation: CastRelation::You,
                guard: StepGuard::Always,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::IfAmountAtLeast {
                    value: AmountValue::Stat(StatValue::OpponentLostLifeThisTurn),
                    minimum: 1,
                    skip: 1,
                },
                Instruction::create_tokens(Card::from_catalogue_id(5296), 1),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::OncePerTurn(&TriggerCondition::BattlefieldDeparture(
                DepartureRule {
                    subtypes: &["Clue"],
                    relation: CastRelation::You,
                    ..DepartureRule::DIES
                },
            )),
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card::from_catalogue_id(5477), 1)],
        },
    ],
    ..CardRules::EMPTY
};
