pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfOffspring,
            &[Instruction::create_tokens(Card(5282), 1)],
        ),
        TriggeredAbility {
            condition: TriggerCondition::LANDFALL,
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::damage(1)],
        },
    ],
    deck_limit: None,
    extras: &CardExtras {
        offspring_cost: Some(generic(2)),
        offspring_copy: Some(Card(5282)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
