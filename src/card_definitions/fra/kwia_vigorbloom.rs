// Pinned Oracle and XMage behavior; gated pending integration and rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::FLYING
        .union(Keywords::VIGILANCE)
        .union(Keywords::LIFELINK),
    triggers: &[
        TriggeredAbility::ward::<2>(),
        TriggeredAbility::untargeted(
            TriggerCondition::OncePerTurn(&TriggerCondition::LifeGained {
                first_only: false,
                own_turn: false,
            }),
            &[Instruction::create_tokens(Card(5453), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
