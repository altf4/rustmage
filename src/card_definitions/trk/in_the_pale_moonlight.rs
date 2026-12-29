// Pinned XMage Saga chapters: the third creates Romulans only after an actual optional sacrifice.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::sacrifice(
                PlayerSet::Opponent,
                SacrificeFilter {
                    tokens: Some(false),
                    ..SacrificeFilter::CREATURE
                },
                1,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::create_tokens(Card(5296), 1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[
                Instruction::may_sacrifice(SacrificeFilter::ARTIFACT_OR_CREATURE, 1),
                Instruction::create_tokens(Card(6012), 2),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
