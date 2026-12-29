pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::draw(1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                subject: DepartureSubject::AttachedToSource,
                ..DepartureRule::CREATURE_DIES
            }),
            &[Instruction::Draw(
                PlayerSet::EventPlayer,
                AmountValue::Fixed(1),
            )],
        ),
    ],

    ..CardRules::EMPTY
};
