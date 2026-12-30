pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(5, TargetRule::graveyard(CREATURE_KIND, TargetRelation::Any)),
        &[
            Instruction::ExileTargetCardsRemember,
            Instruction::OpponentPartitionsRememberedExilesForBattlefield,
        ],
    ),
    ..CardRules::EMPTY
};
