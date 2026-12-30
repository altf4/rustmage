// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
            &[Instruction::discard_from(
                PlayerSet::DamagedPlayer,
                AmountValue::Fixed(1),
            )],
        ),
        TriggeredAbility::dies(&[Instruction::create_tokens(Card::from_catalogue_id(5477), 2)]),
    ],
    ..CardRules::EMPTY
};
