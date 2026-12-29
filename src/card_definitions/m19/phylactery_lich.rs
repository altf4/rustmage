// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::INDESTRUCTIBLE,
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::PutCounterOnControlledPermanent {
            kinds: ARTIFACT_KIND,
            counter: CounterKind::Phylactery,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::StateControllerLacksPermanentWithCounter(CounterKind::Phylactery),
        &[Instruction::SacrificeAbilitySource],
    )],
    ..CardRules::EMPTY
};
