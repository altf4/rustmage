pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule::ENCHANTED_PERMANENT_DIES,
        &[Instruction::ReturnFromDeath(
            ReturnSpec::YOUR_CONTROL.with_counter(CounterKind::PlusOne, 1),
        )],
    )],
    ..CardRules::EMPTY
};
