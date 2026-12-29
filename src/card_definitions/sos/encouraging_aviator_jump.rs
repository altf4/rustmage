// Direct typed behavior; complete Oracle and XMage obligations pinned in paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::attacks(&[Instruction::PrepareSource])],
    extras: &CardExtras {
        prepared_spell: Some(Card(5362)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
