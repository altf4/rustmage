pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::YOUR_END_STEP),
        &[Instruction::Tap(Subject::Source)],
    )],
    activated: &[ActivatedAbility::equip(generic(2))],
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::AttachmentTrigger(0),
                StaticAbilityFragment::attachment_stats(3, 3),
            ],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::AttachedUntap(
                UntapRestriction::ControllerStep,
            )],
        },
    ],
    ..CardRules::EMPTY
};
