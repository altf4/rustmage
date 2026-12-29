pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::grow(Subject::Targets, 2, 2)],
    }],
    extras: &CardExtras {
        adventure_identity: Some("Shrouded Shepherd // Cleave Shadows"),
        adventure_spell: Some(Card(5214)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
