pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::CopyCreatureForAttachment),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
