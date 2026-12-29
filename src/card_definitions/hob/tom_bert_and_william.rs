// Directly authored from complete Oracle and pinned XMage, with CR611.2e entry typing.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::OTHER_CREATURE)),
            ..ActivationCost::mana(generic(1))
        },
        &[
            Instruction::Draw(PlayerSet::Controller, AmountValue::SacrificeCostPower),
            Instruction::discard(1),
        ],
    )],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule {
            subject: DepartureSubject::SelfOnly,
            ..DepartureRule::CREATURE_DIES
        }),
        &[Instruction::ReturnSourceAsArtifact],
    )],
    ..CardRules::EMPTY
};
