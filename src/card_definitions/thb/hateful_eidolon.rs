pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::LIFELINK,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule {
            subject: DepartureSubject::Enchanted { by_you: false },
            ..DepartureRule::CREATURE_DIES
        }),
        &[Instruction::Draw(
            PlayerSet::Controller,
            AmountValue::DeathEventControlledAuras,
        )],
    )],
    ..CardRules::EMPTY
};
