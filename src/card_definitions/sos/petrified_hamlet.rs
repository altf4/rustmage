// Directly authored from the complete pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseLandCardName],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::LandMana {
            recipients: LandManaRecipients::SourceChosenName,
            production: ManaProduction::Fixed([0, 0, 0, 0, 0, 1]),
        }],
    }],
    activated: &[ActivatedAbility::TAP_COLORLESS],
    extras: &CardExtras {
        named_activation_lock: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
