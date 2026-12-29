pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    extras: &CardExtras {
        self_granted_activation_templates: &[0],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::your_permanent(ARTIFACT_KIND)),
        program: &[Instruction::GrantTargetActivationWhileSourceControlled(0)],
    }],
    activated: &[ActivatedAbility::tap(&[Instruction::draw(1)])],
    ..CardRules::EMPTY
};
