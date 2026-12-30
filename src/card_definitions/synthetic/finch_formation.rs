pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfOffspring,
            &[Instruction::create_tokens(Card(5240), 1)],
        ),
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::FLYING,
            }],
        },
    ],
    keywords: Keywords::FLYING,
    deck_limit: None,
    extras: &CardExtras {
        offspring_cost: Some(generic(3)),
        offspring_copy: Some(Card(5240)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
