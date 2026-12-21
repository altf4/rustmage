pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::REACH.union(Keywords::HASTE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfAttacks,
            guard: StepGuard::OpponentHasMoreCardsInHand,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExileTopLibraryRemember {
                players: PlayerSet::Opponent,
                amount: AmountValue::Fixed(1),
            },
            Instruction::GrantExiledResultCastAfterSubtypeAttack("Rogue"),
        ],
    }],
    ..CardRules::EMPTY
};
