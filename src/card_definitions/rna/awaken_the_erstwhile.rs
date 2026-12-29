// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Discard {
                players: PlayerSet::Each,
                amount: DiscardAmount::Hand,
                remember: Some(DiscardResult::PerPlayer),
            },
            Instruction::CreateTokensForRememberedControllers(Card::from_catalogue_id(5258)),
        ],
    ),
    ..CardRules::EMPTY
};
