pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES, 4),
            event: &TriggerCondition::SelfAttacks,
        },
        &[Instruction::CreateTokensAttacking {
            token: Card::from_catalogue_id(18323),
            amount: AmountValue::Fixed(1),
            tapped: true,
        }],
    )],
    ..CardRules::EMPTY
};
