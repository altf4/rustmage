pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MaySacrificeRememberCardTypes {
                filter: SacrificeFilter {
                    kinds: 1 | 2 | 16 | 32 | 64,
                    keywords: Keywords::NONE,
                    nonland: false,
                    source_only: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
                skip: 3,
            },
            Instruction::OpponentMaySacrificeMatchingCardType { skip_if_paid: 2 },
            Instruction::LoseLife(PlayerSet::Opponent, 2),
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    }],
    ..CardRules::EMPTY
};
