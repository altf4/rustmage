// Directly authored from complete pinned Oracle and XMage executable behavior.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LANDFALL,
        &[Instruction::modal(&[
            SpellMode::untargeted(
                "Create a 2/2 white Cat Beast creature token.",
                &[Instruction::create_tokens(Card(5337), 1)],
            ),
            SpellMode::untargeted(
                "Put a +1/+1 counter on each creature you control. Those creatures gain vigilance until end of turn.",
                &[
                    Instruction::put_group_counters(
                        BattlefieldGroup::YOUR_CREATURES,
                        CounterKind::PlusOne,
                        1,
                    ),
                    Instruction::grant_group(BattlefieldGroup::YOUR_CREATURES, Keywords::VIGILANCE),
                ],
            ),
        ])],
    )],
    ..CardRules::EMPTY
};
