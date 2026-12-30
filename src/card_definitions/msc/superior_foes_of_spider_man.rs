// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::ManaValueMinimum {
                filter: &CastFilter::Any,
                minimum: 4,
            },
            ordinal: None,
        },
        &[
            Instruction::may_if(OptionalCondition::LibraryNotEmpty, 1),
            Instruction::exile_for_play(
                AmountValue::Fixed(1),
                ExileWindow::UntilSourceExilesAnother,
            ),
        ],
    )],
    ..CardRules::EMPTY
};
