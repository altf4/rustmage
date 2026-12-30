pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 7),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(
            2,
            TargetRule::Object(ObjectTarget {
                other: true,
                nonland: true,
                ..ObjectTarget::ANY
            }),
        ),
        program: &[Instruction::RETURN_TO_HAND],
    }],
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        adventure_identity: Some("Marang River Regent // Coil and Catch"),
        omen_spell: Some(Card(5223)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
