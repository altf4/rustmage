pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::AttachSource],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::Granted(&TriggerCondition::SelfAttacks),
            &[Instruction::gain_life(2)],
        ),
    ],
    activated: &[ActivatedAbility::equip(generic(2))],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(1, 2),
            StaticAbilityFragment::AttachmentTrigger(1),
        ],
    }],

    ..CardRules::EMPTY
};
