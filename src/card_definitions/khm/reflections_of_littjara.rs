pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::CreatureType),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::SourceChosenCreatureType,
            ordinal: None,
        },
        &[Instruction::CopyCapturedSpell {
            count: SpellCopyCount::Fixed(1),
            retarget: false,
            modification: CapturedSpellModification::None,
        }],
    )],
    ..CardRules::EMPTY
};
