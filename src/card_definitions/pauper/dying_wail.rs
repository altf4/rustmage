pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            subject: DepartureSubject::AttachedToSource,
            ..DepartureRule::CREATURE_DIES
        }),
        targets: one(TargetRule::PLAYER),
        program: &[Instruction::discard_from(
            PlayerSet::Targeted,
            AmountValue::Fixed(2),
        )],
    }],

    ..CardRules::EMPTY
};
