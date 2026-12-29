pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(2, TargetRule::CREATURE),
        &[
            Instruction::Tap(Subject::Targets),
            Instruction::create_tokens(Card::from_catalogue_id(5296), 1),
        ],
    ),
    ..CardRules::EMPTY
};
