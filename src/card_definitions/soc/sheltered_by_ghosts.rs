pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::YOUR_CREATURE)),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::Object(ObjectTarget {
                nonland: true,
                ..ObjectTarget::OPPONENTS
            })),
            program: &[Instruction::ExileUntilSourceLeaves(ExileFollowUp::None)],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::Granted(&TriggerCondition::Ward),
            &[Instruction::counter_unless_pay::<2>(
                CounterSubject::Related,
            )],
        ),
    ],
    aura: Some(AuraSpec::YOUR_CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(1, 0),
            StaticAbilityFragment::AttachmentKeywords(Keywords::LIFELINK),
            StaticAbilityFragment::AttachmentTrigger(1),
        ],
    }],
    ..CardRules::EMPTY
};
