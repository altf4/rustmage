pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        note_controller_life_as_enters: true,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_UPKEEP,
            &[
                Instruction::DrawIfLifeAtLeastSourceNote,
                Instruction::NoteControllerLife,
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Colors {
                    filter: &CastFilter::Any,
                    mask: colors::WHITE,
                },
                ordinal: None,
            },
            &[Instruction::gain_life(1)],
        ),
    ],
    ..CardRules::EMPTY
};
