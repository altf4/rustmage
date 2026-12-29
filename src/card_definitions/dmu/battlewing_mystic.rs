pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfKicked,
        &[
            Instruction::discard_hand(PlayerSet::Controller),
            Instruction::draw(2),
        ],
    )],
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::RED),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
