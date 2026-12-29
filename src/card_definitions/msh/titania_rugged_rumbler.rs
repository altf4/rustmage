// Whole-card direct Oracle behavior, with independent hybrid and additional costs.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Ward,
        &[Instruction::CounterRelatedUnlessDiscard {
            alternative: Some(generic(2)),
        }],
    )],
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::DISCARD),
        cost_alternatives: &[ManaCost::with_symbols(2, &[ChoiceColor::Black])],
        additional_mana_alternative: Some(generic(2)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
