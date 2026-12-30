// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::enters_you(EntryPredicate::SourceChosenCreatureType),
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::Charge,
                1,
            )],
        ),
        TriggeredAbility::DELAYED_SPELL_COPY,
    ],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            remove: Some((Some(CounterKind::Charge), 3)),
            ..ActivationCost::TAP
        },
        &[Instruction::CopyNextInstantSorcery { ability: 1 }],
    )],
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::CreatureType),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
