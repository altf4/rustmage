pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, TargetRule::in_your_graveyard(ARTIFACT_KIND)),
        &[
            Instruction::PutOwnGraveyardTargetsOnTop,
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
