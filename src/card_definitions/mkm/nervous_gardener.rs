pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfTurnedFaceUp,
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::LandWithBasicLandType,
            1,
        ))],
    )],
    extras: &CardExtras {
        disguise: Some(DisguiseSpec::fixed(ManaCost::GREEN)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
