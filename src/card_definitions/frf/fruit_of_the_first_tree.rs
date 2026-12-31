pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule::ENCHANTED_PERMANENT_DIES,
        &[
            Instruction::GainLife(PlayerSet::Controller, AmountValue::DeathEventToughness),
            Instruction::Draw(PlayerSet::Controller, AmountValue::DeathEventToughness),
        ],
    )],
    ..CardRules::EMPTY
};
