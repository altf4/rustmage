// Whole-card typed Oracle behavior; complete XMage source pinned beside this file.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LifeGained {
            first_only: true,
            own_turn: false,
        },
        &[Instruction::PrepareSource],
    )],
    extras: &CardExtras {
        prepared_spell: Some(Card(5372)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
