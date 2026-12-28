// Complete Sentry behavior; the targeted opponent owns the exact Void factory.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING
        .union(Keywords::VIGILANCE)
        .union(Keywords::INDESTRUCTIBLE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: true,
        })),
        program: &[Instruction::CreateTokens {
            players: PlayerSet::Targeted,
            token: Card(5394),
            amount: AmountValue::Fixed(1),
            tapped: false,
        }],
    }],
    ..CardRules::EMPTY
};
