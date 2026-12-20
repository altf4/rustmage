pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::LIFELINK,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::PutDepartedSourceOnLibraryBottom],
    }],
    extras: &CardExtras {
        adventure_identity: Some("Murderous Rider // Swift End"),
        adventure_spell: Some(Card(10455)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
