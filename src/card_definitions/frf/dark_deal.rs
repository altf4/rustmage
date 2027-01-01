pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Discard {
                players: PlayerSet::Each,
                amount: DiscardAmount::Hand,
                remember: Some(DiscardResult::PerPlayer),
            },
            Instruction::DrawForRememberedControllersMinus(1),
        ],
    ),
    ..CardRules::EMPTY
};
