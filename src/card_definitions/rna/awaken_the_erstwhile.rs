// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DiscardHandRememberControllers(PlayerSet::Each),
            Instruction::CreateTokensForRememberedControllers(Card::from_catalogue_id(5258)),
        ],
    ),
    ..CardRules::EMPTY
};
