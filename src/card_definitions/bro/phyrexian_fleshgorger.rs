pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 5),
    keywords: Keywords::MENACE.union(Keywords::LIFELINK),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Ward,
        &[Instruction::CounterUnlessPayCosts {
            subject: CounterSubject::Related,
            costs: &[ResolutionCost {
                life: Some(AmountValue::SourcePower),
                ..ResolutionCost::FREE
            }],
            exile: false,
        }],
    )],
    extras: &CardExtras {
        prototype: Some(Card::from_catalogue_id(6958)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
