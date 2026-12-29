// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::YOUR_CREATURE)),
    extras: &CardExtras::TRANSFORMING,
    aura: Some(AuraSpec::YOUR_CREATURE),
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule::ENCHANTED_PERMANENT_DIES,
        &[
            Instruction::ReturnEventCard(ReturnSpec::YOUR_CONTROL),
            Instruction::ReturnDepartedSourceTransformedUnderControl,
        ],
    )],
    ..CardRules::EMPTY
};
