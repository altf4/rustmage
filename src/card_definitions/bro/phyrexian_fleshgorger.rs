pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 5),
    keywords: Keywords::MENACE.union(Keywords::LIFELINK),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Ward,
        &[Instruction::ward_costs(&[ResolutionCost::life(
            AmountValue::SourcePower,
        )])],
    )],
    extras: &CardExtras {
        prototype: Some(Card::from_catalogue_id(6958)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
