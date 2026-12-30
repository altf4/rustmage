pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Creatures {
                filter: CreatureFilter {
                    tokens: Some(false),
                    ..CreatureFilter::YOURS
                },
                qualification: DamageQualification::Any,
            },
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        &[Instruction::copy_tokens_with(
            Subject::Entering,
            1,
            CopyExceptions {
                remove_legendary: true,
                ..CopyExceptions::NONE
            },
        )],
    )],
    ..CardRules::EMPTY
};
