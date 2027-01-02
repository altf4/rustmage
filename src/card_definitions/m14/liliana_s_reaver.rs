pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[
            Instruction::discard_from(PlayerSet::DamagedPlayer, AmountValue::Fixed(1)),
            Instruction::create_tapped_tokens(Card::from_catalogue_id(5258), 1),
        ],
    )],
    ..CardRules::EMPTY
};
