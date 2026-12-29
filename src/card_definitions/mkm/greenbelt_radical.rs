pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfTurnedFaceUp,
        &[
            Instruction::put_group_counters(
                BattlefieldGroup::YOUR_CREATURES,
                CounterKind::PlusOne,
                1,
            ),
            Instruction::grant_group(BattlefieldGroup::YOUR_CREATURES, Keywords::TRAMPLE),
        ],
    )],
    extras: &CardExtras {
        disguise: Some(DisguiseSpec::fixed(ManaCost::with_symbols(
            5,
            &[ChoiceColor::Green; 2],
        ))),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
