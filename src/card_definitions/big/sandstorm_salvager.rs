pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5273),
        1,
    )])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(2))
        },
        &[
            Instruction::put_group_counters(
                BattlefieldGroup::YOUR_CREATURE_TOKENS,
                CounterKind::PlusOne,
                1,
            ),
            Instruction::grant_group(BattlefieldGroup::YOUR_CREATURE_TOKENS, Keywords::TRAMPLE),
        ],
    )],
    ..CardRules::EMPTY
};
