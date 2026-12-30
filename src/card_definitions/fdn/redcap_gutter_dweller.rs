// Direct typed behavior from the complete Oracle body and pinned XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::MENACE,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(Card(5323), 2)]),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_UPKEEP,
            &[
                Instruction::may_sacrifice(SacrificeFilter::OTHER_CREATURE, 2),
                Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
                Instruction::exile_and_play_this_turn(1),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
