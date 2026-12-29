// Complete frozen Oracle: chapter packets own exact sources and controllers.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::up_to(1, TargetRule::NONLAND_PERMANENT),
            program: &[Instruction::DESTROY],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::LoseLife(
                PlayerSet::Opponent,
                AmountValue::Fixed(2),
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::LoseLife(
                PlayerSet::Opponent,
                AmountValue::Fixed(2),
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 4 },
            &[Instruction::create_tokens(Card::MshGalactusToken, 1)],
        ),
    ],
    ..CardRules::EMPTY
};
