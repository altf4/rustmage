pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::TRAMPLE.union(Keywords::HASTE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersIfCastByController,
        &[Instruction::copy_tokens(Subject::Source, 2)],
    )],
    extras: &CardExtras {
        prototype: Some(Card::from_catalogue_id(6961)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
