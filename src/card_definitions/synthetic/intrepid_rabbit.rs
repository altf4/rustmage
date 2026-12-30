pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfOffspring,
            &[Instruction::create_tokens(Card(5287), 1)],
        ),
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::grow(Subject::Targets, 1, 1)],
        },
    ],
    deck_limit: None,
    extras: &CardExtras {
        offspring_cost: Some(generic(1)),
        offspring_copy: Some(Card(5287)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
