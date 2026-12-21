pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceDealtCombatDamageToCreature,
        targets: TargetPlan::NONE,
        program: &[Instruction::TapEventObjectAndSkipNextUntap],
    }],
    extras: &CardExtras {
        adventure_identity: Some("Queen of Ice // Rage of Winter"),
        adventure_spell: Some(Card::from_catalogue_id(10420)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
