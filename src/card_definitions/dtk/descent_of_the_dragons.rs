pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, TargetRule::CREATURE),
        &[
            Instruction::DestroyTargetsRememberActualControllers,
            Instruction::CreateTokensForDestroyedCreatures(Card::from_catalogue_id(5293)),
        ],
    ),

    ..CardRules::EMPTY
};
