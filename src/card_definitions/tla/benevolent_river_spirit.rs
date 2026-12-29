// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::ward::<2>(),
        TriggeredAbility::enters(&[Instruction::scry(2)]),
    ],
    extras: &CardExtras {
        waterbend_additional: Some(WaterbendAdditional::Required(5)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
