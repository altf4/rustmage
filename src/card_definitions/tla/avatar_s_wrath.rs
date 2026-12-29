// Direct typed behavior from Oracle and the pinned XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(1, TargetRule::CREATURE),
        &[
            Instruction::AirbendOtherCreatures,
            Instruction::ProhibitOpponentNonhandCastsUntilNextTurn,
            Instruction::ExileResolvingSpell,
        ],
    ),
    ..CardRules::EMPTY
};
