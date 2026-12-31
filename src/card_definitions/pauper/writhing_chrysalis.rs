// Devoid uses the colorless Oracle characteristics despite the colored mana cost.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::REACH,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfCast,
            &[Instruction::create_tokens(Card(13274), 2)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Sacrificed {
                filter: SacrificeFilter {
                    other: true,
                    subtype: Some("Eldrazi"),
                    ..SacrificeFilter::ANY
                },
                own_turn: false,
            },
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
