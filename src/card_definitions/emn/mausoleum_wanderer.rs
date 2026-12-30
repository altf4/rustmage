// Typed rules from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::other_enters_you(EntryPredicate::Permanent {
            kinds: 0,
            subtypes: &["Spirit"],
            tokens: None,
        }),
        &[Instruction::grow(Subject::Source, 1, 1)],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::ZERO.with_self_sacrifice(),
        one(TargetRule::spell(INSTANT_OR_SORCERY)),
        &[Instruction::CounterUnlessPay {
            subject: CounterSubject::Targets,
            costs: &[ResolutionCost::generic(AmountValue::SourcePower)],
            exile: false,
            unpaid_skip: 0,
        }],
    )],
    ..CardRules::EMPTY
};
