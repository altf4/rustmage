pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[
            Instruction::may_pay_generic::<2>(2),
            Instruction::create_tokens(Card::from_catalogue_id(5258), 1),
            Instruction::mill(PlayerSet::Opponent, 2),
        ],
    )],
    ..CardRules::EMPTY
};
