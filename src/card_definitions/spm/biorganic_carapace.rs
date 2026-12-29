pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::AttachSource],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::Granted(&TriggerCondition::COMBAT_DAMAGE_TO_PLAYER),
            &[Instruction::Draw(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::ControlledModifiedCreatures),
            )],
        ),
    ],
    activated: &[ActivatedAbility::equip(generic(2))],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(2, 2),
            StaticAbilityFragment::AttachmentTrigger(1),
        ],
    }],
    ..CardRules::EMPTY
};
