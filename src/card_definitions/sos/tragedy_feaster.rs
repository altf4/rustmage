// Whole-card typed Oracle behavior; complete XMage source pinned beside this file.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 6),
    keywords: Keywords::TRAMPLE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Ward,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::Discard,
                    players: PlayerSet::Opponent,
                    filter: SacrificeFilter::ANY,
                    amount: AmountValue::Fixed(1),
                    optional_skip: Some(1),
                },
                Instruction::Skip(1),
                Instruction::CounterRelated,
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::YOUR_END_STEP,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::If {
                    guard: StepGuard::Expression {
                        value: StatValue::Not(&StatValue::LifeGainOccurredThisTurn),
                        minimum: Some(1),
                        maximum: None,
                    },
                    skip: 1,
                },
                Instruction::sacrifice(PlayerSet::Controller, SacrificeFilter::ANY, 1),
            ],
        },
    ],
    ..CardRules::EMPTY
};
