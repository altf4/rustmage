pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                event: &TriggerCondition::YOUR_UPKEEP,
                guard: StepGuard::at_least(
                    StatValue::Count(CountFilter::controlled(ARTIFACT_KIND)),
                    1,
                ),
            },
            &[Instruction::create_tokens(Card::from_catalogue_id(5266), 1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::PlayerDamaged {
                subject: DamageSubject::Creatures {
                    filter: CreatureFilter::YOURS,
                    qualification: DamageQualification::AllKinds(ARTIFACT_KIND),
                },
                combat_only: true,
                opponent_only: false,
                one_or_more: true,
            },
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
