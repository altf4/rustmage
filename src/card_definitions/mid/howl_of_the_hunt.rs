pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(2, 2),
            StaticAbilityFragment::AttachmentKeywords(Keywords::VIGILANCE),
        ],
    }],
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::at_least(
                StatValue::Sum(&[
                    StatValue::AttachedPermanentHasSubtype("Wolf"),
                    StatValue::AttachedPermanentHasSubtype("Werewolf"),
                ]),
                1,
            ),
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Untap(Subject::Attached)],
    }],
    ..CardRules::EMPTY
};
