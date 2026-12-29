// Complete pinned front-face rules; gated pending validation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ScryOrSurveil,
        &[Instruction::grow(Subject::Source, 1, 1)],
    )],
    extras: &CardExtras {
        enters_prepared: true,
        prepared_spell: Some(Card(5458)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
