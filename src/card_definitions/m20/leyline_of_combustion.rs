pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OpponentTargetsControllerOrPermanents,
        &[Instruction::damage_players(PlayerSet::EventPlayer, 2)],
    )],
    extras: &CardExtras {
        opening_hand_battlefield: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
