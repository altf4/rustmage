pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::Color),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::SourceChosenColor,
            ordinal: None,
        },
        &[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::Fixed(1),
        )],
    )],
    ..CardRules::EMPTY
};
