pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Sacrificed {
            filter: SacrificeFilter {
                other: true,
                ..SacrificeFilter::ANY
            },
            own_turn: false,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::IfThisAbilityResolutionNumber { number: 1, skip: 1 },
            Instruction::GainLife(PlayerSet::Controller, 2),
            Instruction::IfThisAbilityResolutionNumber { number: 2, skip: 1 },
            Instruction::LoseLife(PlayerSet::Opponent, 2),
            Instruction::IfThisAbilityResolutionNumber { number: 3, skip: 1 },
            Instruction::create_tokens(Card(5578), 1),
        ],
    }],
    ..CardRules::EMPTY
};
