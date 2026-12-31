pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::YOUR_CREATURE)),
    aura: Some(AuraSpec::YOUR_CREATURE),
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule::ENCHANTED_PERMANENT_DIES,
        &[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card(5318),
            amount: AmountValue::DeathEventPower,
            tapped: false,
        }],
    )],
    ..CardRules::EMPTY
};
