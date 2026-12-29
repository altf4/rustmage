pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfTargeted {
            relation: CastRelation::Any,
            spells_only: false,
        },
        &[Instruction::ReturnSourceToHand(TargetZone::Battlefield)],
    )],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(3, &[ChoiceColor::Red])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
