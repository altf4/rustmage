pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(3, TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[Instruction::PutOwnGraveyardTargetsOnTop],
    ),
    ..CardRules::EMPTY
};
