pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(3, TargetRule::in_your_graveyard(1)),
        &[Instruction::PutOwnGraveyardTargetsOnTop],
    ),
    ..CardRules::EMPTY
};
