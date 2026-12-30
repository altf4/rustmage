pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        battle_defense: 5,
        ..CardExtras::TRANSFORMING
    },
    triggers: &[TriggeredAbility::enters(&[
        Instruction::put_group_counters(BattlefieldGroup::YOUR_CREATURES, CounterKind::PlusOne, 1),
    ])],
    ..CardRules::EMPTY
};
