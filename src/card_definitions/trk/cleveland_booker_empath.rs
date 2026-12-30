// Pinned Oracle and complete XMage class; Worm token identity is shared TRK 6014.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LANDFALL,
        &[Instruction::create_tokens(Card(6014), 1)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(8)),
        &[Instruction::grow_group(
            BattlefieldGroup::YOUR_CREATURES,
            2,
            0,
        )],
    )],
    ..CardRules::EMPTY
};
