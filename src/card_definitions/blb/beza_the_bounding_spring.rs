const LIFE_TIE_OR_AHEAD: StatValue = StatValue::ControllerHasMostLife;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::If {
                guard: StepGuard::at_least(StatValue::OpponentControlsMoreLands, 1),
                skip: 1,
            },
            Instruction::create_tokens(Card(5302), 1),
            Instruction::If {
                guard: StepGuard::at_least(StatValue::Not(&LIFE_TIE_OR_AHEAD), 1),
                skip: 1,
            },
            Instruction::gain_life(4),
            Instruction::If {
                guard: StepGuard::OpponentControlsMoreCreatures,
                skip: 1,
            },
            Instruction::create_tokens(Card(5317), 2),
            Instruction::If {
                guard: StepGuard::OpponentHasMoreCardsInHand,
                skip: 1,
            },
            Instruction::draw(1),
        ],
    }],
    ..CardRules::EMPTY
};
