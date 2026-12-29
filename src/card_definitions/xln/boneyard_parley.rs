pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(5, TargetRule::graveyard(1, TargetRelation::Any)),
        &[
            Instruction::ExileTargetCardsRemember,
            Instruction::OpponentPartitionsRememberedExilesForBattlefield,
        ],
    ),
    ..CardRules::EMPTY
};
