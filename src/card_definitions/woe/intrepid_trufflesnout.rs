pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksAlone,
        &[Instruction::create_tokens(Card(5246), 1)],
    )],
    extras: &CardExtras {
        adventure_identity: Some("Intrepid Trufflesnout // Go Hog Wild"),
        adventure_spell: Some(Card(5187)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
