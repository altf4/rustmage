pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CHOOSE_CREATURE_TOKEN,
            Instruction::CreateCopyOfRememberedPermanent,
        ],
    ),
    ..CardRules::EMPTY
};
