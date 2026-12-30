pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(1, TargetRule::ARTIFACT_OR_ENCHANTMENT),
        program: &[Instruction::DESTROY],
    }],
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        adventure_identity: Some("Disruptive Stormbrood // Petty Revenge"),
        omen_spell: Some(Card(5234)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
