pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    keywords: Keywords::FLASH,
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule::ENCHANTED_PERMANENT_DIES,
        &[Instruction::ReturnEventCard(ReturnSpec::YOUR_CONTROL)],
    )],
    ..CardRules::EMPTY
};
