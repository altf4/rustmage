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
        &[Instruction::CreateNonlegendaryCopyTokens {
            subject: Subject::Entering,
            amount: 1,
        }],
    )],
    ..CardRules::EMPTY
};
