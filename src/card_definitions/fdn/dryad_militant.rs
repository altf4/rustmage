// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    extras: &CardExtras {
        zone_replacement: Some(ZoneReplacementRule::ExileInstantSorceryCards),
        cost_alternatives: &[ManaCost::with_symbols(0, &[ChoiceColor::White])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
