pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::create_tokens(Card::from_catalogue_id(9299), 1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::ScheduleAttackTriggerThisTurn { ability: 3 }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::add_turn_mana(
                ManaUnit::Colored(ChoiceColor::Red),
                AmountValue::Stat(StatValue::Count(CountFilter {
                    subtype: Some("Berserker"),
                    ..CountFilter::controlled(0)
                })),
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::DelayedCreatureAttacksSubtypeAny(&["Berserker"]),
            &[Instruction::draw(1), Instruction::lose_life(1)],
        ),
    ],
    ..CardRules::EMPTY
};
