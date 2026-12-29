pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfAttacks,
            guard: StepGuard::at_least(StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES, 4),
        },
        &[Instruction::damage_group(
            BattlefieldGroup::OPPOSING_CREATURES,
            AmountValue::Fixed(1),
        )],
    )],
    ..CardRules::EMPTY
};
