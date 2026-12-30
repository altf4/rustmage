pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    keywords: Keywords::FLASH,
    static_groups: &[StaticAbilityGroup {
        line: 3,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(2, 2)],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::AttachedCreatureHasToxic,
            event: &TriggerCondition::SelfEnters,
        },
        &[Instruction::GrantKeywords {
            subject: Subject::Attached,
            keywords: Keywords::HEXPROOF,
        }],
    )],
    ..CardRules::EMPTY
};
