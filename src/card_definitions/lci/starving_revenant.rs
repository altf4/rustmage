const DESCEND: StepGuard = StepGuard::Expression {
    value: StatValue::Count(CountFilter::in_your_graveyard(1 | 2 | 16 | 32 | 64 | 256)),
    minimum: Some(8),
    maximum: None,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ArrangeLibrary {
                    player: PlayerSet::Controller,
                    operation: LibraryArrangement::RememberSurveilKept,
                    amount: AmountValue::Fixed(2),
                },
                Instruction::IfAmountAtLeast {
                    value: AmountValue::RememberedCount,
                    minimum: 1,
                    skip: 2,
                },
                Instruction::draw(1),
                Instruction::lose_life(3),
                Instruction::IfAmountAtLeast {
                    value: AmountValue::RememberedCount,
                    minimum: 2,
                    skip: 2,
                },
                Instruction::draw(1),
                Instruction::lose_life(3),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                guard: DESCEND,
                event: &TriggerCondition::CardDrawn {
                    relation: CastRelation::You,
                    ordinal: None,
                },
            },
            targets: one(TargetRule::OPPONENT),
            program: &[
                Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(1)),
                Instruction::gain_life(1),
            ],
        },
    ],
    ..CardRules::EMPTY
};
