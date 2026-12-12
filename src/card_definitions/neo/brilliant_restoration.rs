pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ReturnOwnedGraveyardPermanentsOfKinds(16 | 32)],
    ),
    ..CardRules::EMPTY
};
