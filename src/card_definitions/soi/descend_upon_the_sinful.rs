pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::affect_group(BattlefieldGroup::CREATURES, BattlefieldGroupEffect::Exile),
            Instruction::If {
                guard: StepGuard::at_least(StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES, 4),
                skip: 1,
            },
            Instruction::create_tokens(Card::from_catalogue_id(9835), 1),
        ],
    ),
    ..CardRules::EMPTY
};
