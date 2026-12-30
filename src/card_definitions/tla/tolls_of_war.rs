pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(Card(5296), 1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::OncePerTurn(&TriggerCondition::Sacrificed {
                filter: SacrificeFilter::ANY,
                own_turn: true,
            }),
            &[Instruction::create_tokens(Card(5272), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
