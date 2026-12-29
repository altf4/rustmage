pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_CREATURE_COMBAT_DAMAGE_TO_PLAYER,
        &[
            Instruction::may(1),
            Instruction::Draw(PlayerSet::Controller, AmountValue::DamageEventAmount),
        ],
    )],
    extras: &CardExtras {
        warp: Some(&WarpSpec::fixed(ManaCost::with_symbols(
            2,
            &[ChoiceColor::Blue; 2],
        ))),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
