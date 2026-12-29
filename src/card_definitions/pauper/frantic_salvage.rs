pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, TargetRule::in_your_graveyard(16)),
        &[
            Instruction::PutOwnGraveyardTargetsOnTop,
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
